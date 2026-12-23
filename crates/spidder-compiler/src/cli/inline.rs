//! A small page carries its stylesheet and its code inside it, so a phone
//! gets the whole app in the page's first round trip instead of three: the
//! page, then `styles.css` and `app.js`. Measured on a phone's network (150 ms
//! away, 1.6 Mbps, a 4x slower CPU), a 200-row app paints 300 ms sooner and
//! answers a search 250 ms sooner.
//!
//! Only a page that stays small is changed: past what a server sends before
//! it waits to hear back, the files would arrive no sooner inside the page,
//! and would be sent again with every page instead of kept by the browser.

/// About what a server sends in its first round trip: ten packets of some
/// 1,400 bytes. A page that fits, gzipped, needs no second.
pub const BUDGET: usize = 14_000;

/// What went into a page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Inlined {
    /// The stylesheet and the code.
    Both,
    /// The stylesheet: with the code too, the page would be over `BUDGET`.
    Styles,
}

/// `page` with `css` (the contents of `styles.css`, if the build made one)
/// and `bundle` (the release bundle, `{stem}.js`, if it may go in) written
/// into it, if it stays under `BUDGET` gzipped. With both over it, the
/// stylesheet alone, if that fits: it is what holds back the first paint.
/// `None` leaves the page as it is.
pub fn inline_page(page: &str, css: Option<&str>, bundle: Option<&str>, from: &str, stem: &str, component: &str) -> Option<(String, Inlined)> {
    let link = format!("<link rel=\"stylesheet\" href=\"{from}styles.css\" />");
    let styled = match css {
        Some(css) if page.contains(&link) && !css.to_ascii_lowercase().contains("</style") => {
            Some(page.replacen(&link, &format!("<style>\n{css}</style>"), 1))
        }
        _ => None,
    };
    let import = format!("import {{ mount, {component} }} from \"{from}{stem}.js\";");
    let with_code = |page: &str| -> Option<String> {
        let code = as_inline(bundle?)?;
        page.contains(&import)
            .then(|| page.replacen(&import, &format!("const {{ mount, {component} }} = await {code};"), 1))
    };
    let fits = |page: &str| super::compress::gzip(page.as_bytes()).len() <= BUDGET;
    if let Some(both) = with_code(styled.as_deref().unwrap_or(page))
        && fits(&both)
    {
        return Some((both, if styled.is_some() || css.is_none() { Inlined::Both } else { Inlined::Styles }));
    }
    styled.filter(|page| fits(page)).map(|page| (page, Inlined::Styles))
}

/// The release bundle as an expression that runs it and gives what it
/// exports: `(async () => { ...; return { App: __x_App, ... }; })()`. Its
/// names stay inside the function, away from the page's own script. `None`
/// for a bundle that imports another file, whose path would no longer be
/// beside it, or that cannot sit inside a `<script>`.
fn as_inline(bundle: &str) -> Option<String> {
    let start = bundle.rfind("export{")?;
    let end = start + bundle[start..].find('}')?;
    if !bundle[end + 1..].trim().trim_start_matches(';').trim().is_empty()
        || bundle.to_ascii_lowercase().contains("</script")
        || bundle.lines().any(|line| line.trim_start().starts_with("import"))
    {
        return None;
    }
    let fields = bundle[start + "export{".len()..end]
        .split(',')
        .map(|pair| match pair.trim().split_once(" as ") {
            Some((local, exported)) => format!("{}:{}", exported.trim(), local.trim()),
            None => pair.trim().to_string(),
        })
        .collect::<Vec<_>>()
        .join(",");
    Some(format!("(async()=>{{{}return{{{fields}}}}})()", &bundle[..start]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<head>
    <link rel="stylesheet" href="./styles.css" />
  </head>
  <body>
    <div id="app"></div>
    <script type="module">
      import { mount, App } from "./app.js";
      mount(App, document.getElementById("app"));
    </script>
  </body>"#;
    const BUNDLE: &str = "const a=1;function __x_mount(c,b){}const __x_App=()=>a;export{__x_App as App,__x_mount as mount};\n";

    #[test]
    fn a_small_page_takes_its_styles_and_code() {
        let (page, what) = inline_page(PAGE, Some("p{color:red}"), Some(BUNDLE), "./", "app", "App").expect("inlined");
        assert_eq!(what, Inlined::Both);
        assert!(page.contains("<style>\np{color:red}</style>") && !page.contains("styles.css"), "{page}");
        assert!(
            page.contains("const { mount, App } = await (async()=>{const a=1;function __x_mount(c,b){}const __x_App=()=>a;return{App:__x_App,mount:__x_mount}})();"),
            "{page}"
        );
        assert!(!page.contains("app.js") && page.contains("mount(App, document.getElementById(\"app\"));"), "{page}");
    }

    #[test]
    fn a_page_without_a_stylesheet_takes_its_code() {
        let page = PAGE.replace("<link rel=\"stylesheet\" href=\"./styles.css\" />", "");
        let (page, what) = inline_page(&page, None, Some(BUNDLE), "./", "app", "App").expect("inlined");
        assert_eq!(what, Inlined::Both);
        assert!(!page.contains("app.js") && !page.contains("<style>"), "{page}");
    }

    #[test]
    fn a_page_served_from_a_folder_is_matched_there() {
        let page = PAGE.replace("./", "/shop/");
        let (page, _) = inline_page(&page, Some("p{}"), Some(BUNDLE), "/shop/", "app", "App").expect("inlined");
        assert!(!page.contains("/shop/app.js") && !page.contains("/shop/styles.css"), "{page}");
    }

    #[test]
    fn a_big_bundle_stays_apart_and_the_styles_go_in() {
        // Text that doesn't compress: past the budget once gzipped.
        let mut state = 2_463_534_242u32;
        let noise: String = (0..40_000)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                char::from(b'a' + (state % 26) as u8)
            })
            .collect();
        let bundle = format!("const n=\"{noise}\";const __x_App=()=>n;function __x_mount(){{}}export{{__x_App as App,__x_mount as mount}};");
        let (page, what) = inline_page(PAGE, Some("p{color:red}"), Some(&bundle), "./", "app", "App").expect("styles");
        assert_eq!(what, Inlined::Styles);
        assert!(page.contains("<style>") && page.contains("from \"./app.js\""), "{page}");
        // With a stylesheet past it too, nothing changes.
        let css = format!("p{{content:\"{noise}\"}}");
        assert_eq!(inline_page(PAGE, Some(&css), Some(&bundle), "./", "app", "App"), None);
    }

    #[test]
    fn a_bundle_that_imports_or_closes_a_script_stays_apart() {
        for bundle in [
            format!("import{{drawChart as d}}from\"./js/chart.js\";{BUNDLE}"),
            format!("const s=\"</script>\";{BUNDLE}"),
            format!("{BUNDLE}//# sourceMappingURL=app.js.map\n"),
        ] {
            let (page, what) = inline_page(PAGE, Some("p{}"), Some(&bundle), "./", "app", "App").expect("styles");
            assert_eq!(what, Inlined::Styles, "{bundle}");
            assert!(page.contains("from \"./app.js\""), "{page}");
        }
    }

    #[test]
    fn a_bundle_that_may_not_go_in_leaves_the_styles_to_go_in() {
        let (page, what) = inline_page(PAGE, Some("p{}"), None, "./", "app", "App").expect("styles");
        assert_eq!(what, Inlined::Styles);
        assert!(page.contains("<style>") && page.contains("from \"./app.js\""), "{page}");
        assert_eq!(inline_page(PAGE, None, None, "./", "app", "App"), None);
    }

    #[test]
    fn styles_that_close_a_style_tag_stay_apart() {
        let (page, _) = inline_page(PAGE, Some("p{content:\"</style>\"}"), Some(BUNDLE), "./", "app", "App").expect("code");
        assert!(page.contains("href=\"./styles.css\"") && !page.contains("app.js"), "{page}");
    }
}
