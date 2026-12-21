//! `spidder deploy`: build, then put the folder online.
//!
//! spidder holds no one's sign-in. GitHub Pages is a branch of the app's own
//! repository, so the build is committed to `gh-pages` with git and pushed,
//! as git would push anything. Every other host has its own tool, signed in
//! once by the person, and spidder runs it on the folder it built.

use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use super::build::{Host, MANIFEST};
use super::{setting, usage_error, BuildArgs};

/// What `deploy` takes besides the options of `build`.
struct Deploy {
    dry_run: bool,
    remote: String,
    branch: String,
    /// The Cloudflare Pages project.
    project: Option<String>,
    /// The Surge domain.
    domain: Option<String>,
}

pub fn command(args: &[String]) -> ExitCode {
    let mut deploy = Deploy {
        dry_run: false,
        remote: "origin".to_string(),
        branch: "gh-pages".to_string(),
        project: setting("project"),
        domain: setting("domain"),
    };
    let mut rest = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().cloned().ok_or_else(|| usage_error(&format!("{arg} needs {name}")));
        let taken = match arg.as_str() {
            "--dry-run" => {
                deploy.dry_run = true;
                Ok(())
            }
            "--remote" => value("a git remote, e.g. origin").map(|value| deploy.remote = value),
            "--branch" => value("a branch, e.g. gh-pages").map(|value| deploy.branch = value),
            "--project" => value("a Cloudflare Pages project").map(|value| deploy.project = Some(value)),
            "--domain" => value("a domain, e.g. myapp.surge.sh").map(|value| deploy.domain = Some(value)),
            _ => {
                rest.push(arg.clone());
                Ok(())
            }
        };
        if let Err(code) = taken {
            return code;
        }
    }
    let build = match BuildArgs::parse(&rest) {
        Ok(build) => build,
        Err(code) => return code,
    };
    match run(&build, &deploy) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failed::Usage(code)) => code,
        Err(Failed::Message(message)) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

enum Failed {
    /// Already reported.
    Usage(ExitCode),
    Message(String),
}

impl From<String> for Failed {
    fn from(message: String) -> Failed {
        Failed::Message(message)
    }
}

fn run(build: &BuildArgs, deploy: &Deploy) -> Result<(), Failed> {
    let app = build.input.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let out = &build.out_dir;
    match build.host {
        Host::GitHub => {
            // Found before building: a project site is served from a folder
            // named after the repository.
            let site = github_site(app, &deploy.remote)?;
            let base = site.base(app);
            if build.base.is_none() && base != "/" {
                println!("Serving from {base}, as GitHub Pages serves {}: --base sets another folder", site.url(&base));
            }
            build.build(&base).map_err(Failed::Usage)?;
            let given = build.base.as_deref().and_then(|given| super::build::folder(given).ok());
            let shown = site.url(given.as_deref().unwrap_or(&base));
            if deploy.dry_run {
                println!("Would commit {}/ to {} and push it to {} ({shown})", out.display(), deploy.branch, deploy.remote);
                return Ok(());
            }
            match push_branch(app, out, deploy)? {
                Pushed::Unchanged => {
                    println!("Nothing changed since the last deploy: {} already holds this build.", deploy.branch);
                }
                pushed => {
                    println!(
                        "Pushed {}/ to {} on {}. It shows at {shown} once GitHub Pages has published it.",
                        out.display(),
                        deploy.branch,
                        deploy.remote
                    );
                    if pushed == Pushed::New {
                        println!(
                            "The first time: in the repository's Settings, under Pages, set the source to the {} branch.",
                            deploy.branch
                        );
                    }
                }
            }
            Ok(())
        }
        host => {
            build.build("/").map_err(Failed::Usage)?;
            let (program, args, install) = host_tool(host, out, app, deploy);
            let shown = std::iter::once(program).chain(args.iter().map(String::as_str)).map(quoted).collect::<Vec<_>>().join(" ");
            if deploy.dry_run {
                println!("Would run: {shown}");
                return Ok(());
            }
            println!("Running: {shown}");
            let status = tool(program).args(&args).status().map_err(|err| match err.kind() {
                std::io::ErrorKind::NotFound => format!("`{program}` is not installed. {install}"),
                _ => format!("cannot run `{program}`: {err}"),
            })?;
            if !status.success() {
                return Err(format!("`{program}` did not finish the deploy ({status}): see what it printed above").into());
            }
            Ok(())
        }
    }
}

/// The host's own tool and its arguments, to upload `out`, and how to
/// install it.
fn host_tool(host: Host, out: &Path, app: &Path, deploy: &Deploy) -> (&'static str, Vec<String>, &'static str) {
    let dir = out.display().to_string();
    match host {
        Host::Netlify => (
            "netlify",
            vec!["deploy".into(), "--dir".into(), dir, "--prod".into()],
            "Install it with `npm install -g netlify-cli`, then sign in with `netlify login`.",
        ),
        // `vercel.json` is in the folder, so the folder is what is deployed.
        Host::Vercel => (
            "vercel",
            vec!["deploy".into(), dir, "--prod".into()],
            "Install it with `npm install -g vercel`, then sign in with `vercel login`.",
        ),
        Host::Cloudflare => {
            let project = deploy.project.clone().unwrap_or_else(|| project_name(app));
            (
                "wrangler",
                vec!["pages".into(), "deploy".into(), dir, "--project-name".into(), project],
                "Install it with `npm install -g wrangler`, then sign in with `wrangler login`.",
            )
        }
        Host::Surge => {
            let mut args = vec![dir];
            args.extend(deploy.domain.clone());
            ("surge", args, "Install it with `npm install -g surge`; it asks you to sign in the first time.")
        }
        Host::GitHub => unreachable!("pushed with git"),
    }
}

/// A Cloudflare Pages project name from the app's folder: lowercase
/// letters, digits and dashes.
fn project_name(app: &Path) -> String {
    let folder = std::fs::canonicalize(app).ok().and_then(|path| path.file_name().map(|name| name.to_string_lossy().to_string()));
    let mut name = String::new();
    for c in folder.unwrap_or_default().to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c);
        } else if !name.ends_with('-') {
            name.push('-');
        }
    }
    let name = name.trim_matches('-').to_string();
    if name.is_empty() { "spidder-app".to_string() } else { name }
}

/// A program, found as npm installs it on Windows, as `name.cmd`.
fn tool(program: &str) -> Command {
    if cfg!(windows) {
        let found = std::env::var_os("PATH")
            .map(|path| std::env::split_paths(&path).any(|folder| folder.join(format!("{program}.cmd")).is_file()))
            .unwrap_or(false);
        if found {
            return Command::new(format!("{program}.cmd"));
        }
    }
    Command::new(program)
}

fn quoted(arg: &str) -> String {
    if !arg.is_empty() && arg.chars().all(|c| c.is_ascii_alphanumeric() || "-_./:=@".contains(c)) {
        arg.to_string()
    } else {
        format!("'{}'", arg.replace('\'', r"'\''"))
    }
}

/// The GitHub repository the app's folder is in, from its remote's URL.
struct Site {
    owner: String,
    repo: String,
}

impl Site {
    /// The folder GitHub Pages serves the site from: the root for a user's
    /// own site (`you.github.io`) or one with its own domain (a `CNAME` in
    /// `public/`), else a folder named after the repository.
    fn base(&self, app: &Path) -> String {
        let user_site = self.repo.eq_ignore_ascii_case(&format!("{}.github.io", self.owner));
        if user_site || app.join("public/CNAME").is_file() {
            "/".to_string()
        } else {
            format!("/{}/", self.repo)
        }
    }

    fn url(&self, base: &str) -> String {
        format!("https://{}.github.io{base}", self.owner.to_lowercase())
    }
}

fn github_site(app: &Path, remote: &str) -> Result<Site, Failed> {
    // As written, before any `insteadOf` rewrites it.
    let url = git(app, &["config", "--get", &format!("remote.{remote}.url")]).map_err(|_| {
        Failed::Message(match git(app, &["rev-parse", "--git-dir"]) {
            Err(_) => format!(
                "{} is not in a git repository, and GitHub Pages serves a branch of one: \
                 create the repository on GitHub, push the app to it, and deploy again. \
                 Or name another host: --host netlify, vercel, cloudflare or surge",
                shown_folder(app)
            ),
            Ok(_) => format!(
                "this repository has no remote named `{remote}`: add the GitHub repository with \
                 `git remote add {remote} <its URL>`, or name another with --remote"
            ),
        })
    })?;
    parse_github(&url).ok_or_else(|| {
        Failed::Message(format!(
            "the remote `{remote}` is {url}, not a GitHub repository, so GitHub Pages cannot serve it: \
             name a GitHub remote with --remote, or another host with --host"
        ))
    })
}

fn shown_folder(app: &Path) -> String {
    std::fs::canonicalize(app).unwrap_or_else(|_| app.to_path_buf()).display().to_string()
}

/// `owner` and `repo` from `https://github.com/owner/repo.git`,
/// `git@github.com:owner/repo.git` or `ssh://git@github.com/owner/repo`.
fn parse_github(url: &str) -> Option<Site> {
    let url = url.trim();
    let after = url.split_once("github.com").map(|(_, rest)| rest)?;
    let path = after.trim_start_matches([':', '/']);
    let mut parts = path.trim_end_matches('/').split('/');
    let owner = parts.next().filter(|owner| !owner.is_empty())?.to_string();
    let repo = parts.next()?.trim_end_matches(".git").to_string();
    (!repo.is_empty() && parts.next().is_none()).then_some(Site { owner, repo })
}

#[derive(PartialEq)]
enum Pushed {
    /// The branch already held this build.
    Unchanged,
    /// The remote had no such branch before.
    New,
    Updated,
}

/// Commit `out` as the whole of `branch`, on top of what the remote has
/// there, and push it. The app's own branch, index and files are not
/// touched: the commit is made in an index of its own.
fn push_branch(app: &Path, out: &Path, deploy: &Deploy) -> Result<Pushed, Failed> {
    let git_dir = git(app, &["rev-parse", "--absolute-git-dir"])?;
    let out = std::fs::canonicalize(out).map_err(|err| format!("cannot read {}: {err}", out.display()))?;
    // GitHub Pages runs Jekyll on a branch, which leaves out folders whose
    // names start with `_`, such as `_pages/`: this file turns that off.
    std::fs::write(out.join(".nojekyll"), "").map_err(|err| format!("cannot write {}: {err}", out.join(".nojekyll").display()))?;

    let index = std::env::temp_dir().join(format!("spidder-deploy-{}.index", std::process::id()));
    let _ = std::fs::remove_file(&index);
    let staged = (|| -> Result<String, String> {
        let in_out = |args: &[&str]| -> Result<String, String> {
            run_git(
                Command::new("git")
                    .arg("--git-dir")
                    .arg(&git_dir)
                    .arg("--work-tree")
                    .arg(&out)
                    .args(args)
                    .current_dir(&out)
                    .env("GIT_INDEX_FILE", &index),
            )
        };
        // Everything in the folder, even what a .gitignore would leave out,
        // but the list of what the build wrote.
        in_out(&["add", "--all", "--force", "--", ".", &format!(":(exclude){MANIFEST}")])?;
        in_out(&["write-tree"])
    })();
    let _ = std::fs::remove_file(&index);
    let tree = staged?;

    // On top of the remote's branch when it has one, so the push is a
    // fast-forward; else on top of a local one; else a branch of its own.
    let tracking = format!("refs/remotes/{}/{}", deploy.remote, deploy.branch);
    let fetched =
        git(app, &["fetch", "--quiet", &deploy.remote, &format!("+refs/heads/{}:{tracking}", deploy.branch)]).is_ok();
    let remote_tip = if fetched { git(app, &["rev-parse", "--verify", "--quiet", &tracking]).ok() } else { None };
    let new = remote_tip.is_none();
    let parent =
        remote_tip.or_else(|| git(app, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{}", deploy.branch)]).ok());
    if let Some(parent) = parent.as_ref().filter(|_| !new)
        && git(app, &["rev-parse", &format!("{parent}^{{tree}}")]).ok().as_deref() == Some(tree.as_str())
    {
        return Ok(Pushed::Unchanged);
    }
    let from = git(app, &["rev-parse", "--short", "HEAD"]).ok();
    let message = match from {
        Some(commit) => format!("Deploy {commit} with spidder build"),
        None => "Deploy with spidder build".to_string(),
    };
    let mut args = vec!["commit-tree", tree.as_str(), "-m", message.as_str()];
    if let Some(parent) = &parent {
        args.extend(["-p", parent.as_str()]);
    }
    let commit = git(app, &args)?;
    git(app, &["update-ref", &format!("refs/heads/{}", deploy.branch), &commit])?;
    // Asks for a password, if git needs one, in this terminal.
    let pushed = Command::new("git")
        .args(["push", &deploy.remote, &format!("{commit}:refs/heads/{}", deploy.branch)])
        .current_dir(app)
        .status()
        .map_err(|err| format!("cannot run git: {err}"))?;
    if !pushed.success() {
        return Err(format!("git could not push to {}: see what it printed above", deploy.remote).into());
    }
    Ok(if new { Pushed::New } else { Pushed::Updated })
}

/// Run git in `folder`, returning what it printed, trimmed.
fn git(folder: &Path, args: &[&str]) -> Result<String, String> {
    run_git(Command::new("git").args(args).current_dir(folder))
}

fn run_git(command: &mut Command) -> Result<String, String> {
    let output = command.stdin(Stdio::null()).output().map_err(|err| match err.kind() {
        std::io::ErrorKind::NotFound => "git is not installed, and GitHub Pages is deployed with it".to_string(),
        _ => format!("cannot run git: {err}"),
    })?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(format!("git failed: {}", String::from_utf8_lossy(&output.stderr).trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn github_remotes_are_read_in_every_form() {
        for url in [
            "https://github.com/ada/notes.git",
            "https://github.com/ada/notes",
            "git@github.com:ada/notes.git",
            "ssh://git@github.com/ada/notes",
            "https://github.com/ada/notes/",
        ] {
            let site = parse_github(url).unwrap_or_else(|| panic!("{url}"));
            assert_eq!((site.owner.as_str(), site.repo.as_str()), ("ada", "notes"), "{url}");
        }
        assert!(parse_github("https://gitlab.com/ada/notes.git").is_none());
        assert!(parse_github("https://github.com/ada").is_none());
    }

    #[test]
    fn a_project_site_is_served_from_its_folder() {
        let app = PathBuf::from("/nowhere");
        let project = Site { owner: "Ada".into(), repo: "notes".into() };
        assert_eq!(project.base(&app), "/notes/");
        assert_eq!(project.url("/notes/"), "https://ada.github.io/notes/");
        let own = Site { owner: "Ada".into(), repo: "ada.github.io".into() };
        assert_eq!(own.base(&app), "/");
    }

    #[test]
    fn a_project_name_is_made_from_the_folder() {
        let dir = std::env::temp_dir().join(format!("spidder-deploy-name-{}", std::process::id())).join("My Cool_App");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(project_name(&dir), "my-cool-app");
        assert_eq!(quoted("dist"), "dist");
        assert_eq!(quoted("my dist"), "'my dist'");
    }
}
