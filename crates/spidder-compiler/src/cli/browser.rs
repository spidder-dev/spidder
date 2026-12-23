//! A browser already on the machine, for `spidder test`: found by name,
//! started headless with a profile of its own, and stopped when the run
//! ends. Nothing is downloaded.
//!
//! Chrome, Chromium, Edge and Firefox are looked for in that order, where
//! each installs itself on Linux, macOS and Windows. `--browser NAME` picks
//! one, and `SPIDDER_BROWSER` names a program to run instead.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// The browsers `--browser` knows, in the order they are looked for.
pub const NAMES: &[&str] = &["chrome", "chromium", "edge", "firefox"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Engine {
    /// Chrome, Chromium and Edge: one engine, one set of flags.
    Chromium,
    Firefox,
}

#[derive(Debug, Clone)]
pub struct Browser {
    /// As shown: `Chrome`, `Firefox`.
    pub name: String,
    pub program: PathBuf,
    pub engine: Engine,
}

/// The browser to run tests in: `wanted` (a name in `NAMES`), else
/// `SPIDDER_BROWSER`, else the first one installed.
pub fn find(wanted: Option<&str>) -> Result<Browser, String> {
    if wanted.is_none()
        && let Some(program) = std::env::var_os("SPIDDER_BROWSER").filter(|value| !value.is_empty())
    {
        let program = PathBuf::from(program);
        let file = program.file_name().map(|name| name.to_string_lossy().to_lowercase()).unwrap_or_default();
        let engine = if file.contains("firefox") { Engine::Firefox } else { Engine::Chromium };
        // Named for what it is where that shows, else by its path: a
        // message about it then names the program that was set.
        let name = if engine == Engine::Firefox {
            "Firefox".to_string()
        } else if file.contains("chromium") {
            "Chromium".to_string()
        } else if file.contains("chrome") {
            "Chrome".to_string()
        } else if file.contains("edge") {
            "Edge".to_string()
        } else {
            program.display().to_string()
        };
        if !program.is_file() {
            return Err(format!("SPIDDER_BROWSER names {}, which is not a file", program.display()));
        }
        return Ok(Browser { name, program, engine });
    }
    let names: Vec<&str> = match wanted {
        Some(wanted) if NAMES.contains(&wanted) => vec![wanted],
        Some(wanted) => {
            return Err(format!("no browser called `{wanted}`: use {}", NAMES.join(", ")));
        }
        None => NAMES.to_vec(),
    };
    for name in &names {
        if let Some(program) = candidates(name).into_iter().find(|path| path.is_file()) {
            let engine = if *name == "firefox" { Engine::Firefox } else { Engine::Chromium };
            return Ok(Browser { name: shown(name).to_string(), program, engine });
        }
    }
    Err(match wanted {
        Some(wanted) => format!(
            "{} is not installed, or not where it installs itself. Set SPIDDER_BROWSER to its program",
            shown(wanted)
        ),
        None => "no browser found on this machine: install Chrome, Chromium, Edge or Firefox, or set \
                 SPIDDER_BROWSER to a browser's program"
            .to_string(),
    })
}

fn shown(name: &str) -> &str {
    match name {
        "chrome" => "Chrome",
        "chromium" => "Chromium",
        "edge" => "Edge",
        _ => "Firefox",
    }
}

/// Where `name` installs itself on this system, most likely first.
fn candidates(name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if cfg!(target_os = "macos") {
        let app = match name {
            "chrome" => "Google Chrome.app/Contents/MacOS/Google Chrome",
            "chromium" => "Chromium.app/Contents/MacOS/Chromium",
            "edge" => "Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            _ => "Firefox.app/Contents/MacOS/firefox",
        };
        found.push(Path::new("/Applications").join(app));
        if let Some(home) = std::env::var_os("HOME") {
            found.push(Path::new(&home).join("Applications").join(app));
        }
    } else if cfg!(windows) {
        let program = match name {
            "chrome" => r"Google\Chrome\Application\chrome.exe",
            "chromium" => r"Chromium\Application\chrome.exe",
            "edge" => r"Microsoft\Edge\Application\msedge.exe",
            _ => r"Mozilla Firefox\firefox.exe",
        };
        for folder in ["ProgramFiles", "ProgramFiles(x86)", "LocalAppData"] {
            if let Some(folder) = std::env::var_os(folder) {
                found.push(Path::new(&folder).join(program));
            }
        }
    }
    // On Linux, and anywhere a browser put itself on the PATH.
    let commands: &[&str] = match name {
        "chrome" => &["google-chrome", "google-chrome-stable", "chrome"],
        "chromium" => &["chromium", "chromium-browser"],
        "edge" => &["microsoft-edge", "microsoft-edge-stable", "msedge"],
        _ => &["firefox"],
    };
    if let Some(path) = std::env::var_os("PATH") {
        for folder in std::env::split_paths(&path) {
            for command in commands {
                found.push(folder.join(if cfg!(windows) { format!("{command}.exe") } else { command.to_string() }));
            }
        }
    }
    found
}

/// A browser this run started. Dropping it stops the browser and removes
/// its profile.
pub struct Running {
    child: Child,
    profile: PathBuf,
    engine: Engine,
    name: String,
}

impl Running {
    /// Whether the browser has quit by itself, and how.
    pub fn exited(&mut self) -> Option<String> {
        self.child.try_wait().ok().flatten().map(|status| status.to_string())
    }
}

impl Running {
    /// Wait up to `limit` for the browser to quit: whether it did.
    fn quits_within(&mut self, limit: Duration) -> bool {
        let until = Instant::now() + limit;
        loop {
            if self.child.try_wait().ok().flatten().is_some() {
                return true;
            }
            if Instant::now() >= until {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // Firefox quits by itself when the page closes its window, which
        // the page does once the tests are done. A signal may not reach it:
        // as a snap, it takes them only from programs outside any sandbox,
        // and VS Code's terminal on Ubuntu is in one.
        let quit = (self.engine == Engine::Firefox && self.quits_within(Duration::from_secs(5)))
            || (self.child.kill().is_ok() && self.quits_within(Duration::from_secs(2)));
        if !quit && self.child.try_wait().ok().flatten().is_none() {
            eprintln!(
                "warning: could not stop {} (process {}): it is headless, with no window to close. \
                 Stop it with `kill {}` in a terminal outside VS Code",
                self.name,
                self.child.id(),
                self.child.id()
            );
            return;
        }
        remove_profile(&self.profile);
    }
}

/// Remove a profile. Chrome's helper processes outlive it by a moment and
/// may write to it meanwhile, so try for up to a second.
fn remove_profile(profile: &Path) {
    for _ in 0..40 {
        let _ = std::fs::remove_dir_all(profile);
        std::thread::sleep(Duration::from_millis(25));
        if !profile.exists() {
            return;
        }
    }
}

/// Remove the profiles of runs that were stopped before they could, as by
/// Ctrl+C: on Linux, those whose process is gone.
fn remove_stale_profiles(folder: &Path) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(pid) = name.strip_prefix("spidder-test-").and_then(|pid| pid.parse::<u32>().ok()) else { continue };
        if pid != std::process::id() && !Path::new("/proc").join(pid.to_string()).exists() {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Start `browser` headless at `url`, with a new, empty profile, so it
/// never touches the developer's own and runs beside an open window.
pub fn launch(browser: &Browser, url: &str) -> Result<Running, String> {
    let profile = profile_folder(browser);
    if let Some(folder) = profile.parent() {
        remove_stale_profiles(folder);
    }
    std::fs::create_dir_all(&profile).map_err(|err| format!("cannot create {}: {err}", profile.display()))?;
    let mut command = Command::new(&browser.program);
    match browser.engine {
        Engine::Chromium => {
            command.args([
                "--headless=new",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-extensions",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-default-apps",
                "--disable-sync",
                "--mute-audio",
            ]);
            command.arg(format!("--user-data-dir={}", profile.display()));
            // Chrome's sandbox refuses to start as root, as in a container.
            if running_as_root() {
                command.arg("--no-sandbox");
            }
        }
        Engine::Firefox => {
            // No first-run pages or prompts in a new profile.
            let prefs = [
                ("browser.shell.checkDefaultBrowser", "false"),
                ("browser.aboutwelcome.enabled", "false"),
                ("browser.startup.homepage_override.mstone", "\"ignore\""),
                ("datareporting.policy.dataSubmissionEnabled", "false"),
                ("toolkit.telemetry.reportingpolicy.firstRun", "false"),
                ("app.update.disabledForTesting", "true"),
                // So the page can close the window when it is done, and
                // Firefox quits.
                ("dom.allow_scripts_to_close_windows", "true"),
            ];
            let user_js: String =
                prefs.iter().map(|(name, value)| format!("user_pref(\"{name}\", {value});\n")).collect();
            std::fs::write(profile.join("user.js"), user_js)
                .map_err(|err| format!("cannot write to {}: {err}", profile.display()))?;
            command.arg("--headless").arg("--no-remote").arg("--profile").arg(&profile);
        }
    }
    command.arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let child = command
        .spawn()
        .map_err(|err| format!("cannot start {} ({}): {err}", browser.name, browser.program.display()))?;
    Ok(Running { child, profile, engine: browser.engine, name: browser.name.clone() })
}

/// A new folder for the browser's profile. Firefox installed as a snap
/// (Ubuntu's) can only read folders under `~/snap/firefox`.
fn profile_folder(browser: &Browser) -> PathBuf {
    let name = format!("spidder-test-{}", std::process::id());
    let snap = browser.engine == Engine::Firefox
        && cfg!(target_os = "linux")
        && Path::new("/snap/bin/firefox").exists()
        && (browser.program == Path::new("/usr/bin/firefox") || browser.program.starts_with("/snap"));
    match std::env::var_os("HOME") {
        Some(home) if snap => Path::new(&home).join("snap/firefox/common").join(name),
        _ => std::env::temp_dir().join(name),
    }
}

fn running_as_root() -> bool {
    cfg!(target_os = "linux")
        && std::fs::read_to_string("/proc/self/status").is_ok_and(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("Uid:"))
                .and_then(|ids| ids.split_whitespace().next().map(|id| id == "0"))
                .unwrap_or(false)
        })
}

/// Open `url` in the developer's own browser, for `spidder test --open`.
pub fn open(url: &str) -> Result<(), String> {
    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]);
        command
    } else {
        Command::new("xdg-open")
    };
    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("cannot open a browser ({err}): open {url} yourself"))
}
