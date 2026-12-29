//! The elements and attributes added in 0.19 and 0.20: what they compile to, how the later elements give
//! way to an app's own names, and the errors for a misspelled attribute or a child of a void element.

use spidder_compiler::compile;

fn app(view: &str) -> String {
    format!("@component\ndef App():\n    return {view}\n")
}

fn js(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("should compile:\n{source}\n{}", err.report(source, "app.py")))
}

fn rejects(source: &str, wanted: &str) {
    let err = compile(source).expect_err("should reject");
    let report = err.report(source, "app.py");
    assert!(report.contains(wanted), "wanted {wanted:?} in:\n{report}");
}

#[test]
fn the_new_html_elements_are_made() {
    let out = js(&app(
        r#"div(children=[
        details(summary("More"), p("Hidden until opened"), open=True),
        figure(img(src="https://example.com/a.png", alt=""), figcaption("A caption")),
        blockquote(p("Quoted"), cite="https://example.com/source"),
        dl(dt("Term"), dd("Definition")),
        p("Line", br(), "break", sup("2"), sub("i"), mark("found"), abbr("HTML", title="HyperText Markup Language")),
        time("Monday", datetime="2026-12-21"),
        progress(value=3, max=10),
        meter(value=0.6, low=0.3, high=0.8, optimum=1),
        table(caption("Totals"), colgroup(col(span=2)), tfoot(tr(td("Sum")))),
        select(optgroup(option("A"), label="Group")),
        video(source(src="https://example.com/a.webm", type="video/webm"), track(src="https://example.com/a.vtt", kind="captions", srclang="en", label="English", default=True), controls=True, playsinline=True),
        audio(src="https://example.com/a.mp3", controls=True, preload="none"),
        canvas(width=300, height=150),
        iframe(src="https://example.com", title="Example", loading="lazy", sandbox="allow-scripts", allowfullscreen=True),
        picture(source(srcset="https://example.com/a.avif", type="image/avif"), img(src="https://example.com/a.png", alt="")),
    ])"#,
    ));
    for tag in [
        "details", "summary", "figure", "figcaption", "blockquote", "dl", "dt", "dd", "br", "sup", "sub", "mark",
        "abbr", "time", "progress", "meter", "caption", "colgroup", "col", "tfoot", "optgroup", "video", "source",
        "track", "audio", "canvas", "iframe", "picture",
    ] {
        assert!(out.contains(&format!("document.createElement(\"{tag}\")")), "no <{tag}>:\n{out}");
    }
    for attr in ["\"open\"", "\"datetime\"", "\"optimum\"", "\"srclang\"", "\"playsinline\"", "\"sandbox\"", "\"allowfullscreen\""] {
        assert!(out.contains(attr), "no {attr}:\n{out}");
    }
}

#[test]
fn svg_shapes_text_and_gradients_are_made_in_the_svg_namespace() {
    let out = js(&app(
        r#"svg(view_box="0 0 100 50", preserve_aspect_ratio="none", children=[
        defs(linear_gradient(stop(offset="0", stop_color="red"), stop(offset="1", stop_color="blue", stop_opacity="0.5"), id="fade", gradient_units="userSpaceOnUse")),
        g(rect(x=0, y=0, width=10, height=20, rx=2, fill="url(#fade)"), transform="translate(5 5)"),
        line(x1=0, y1=0, x2=100, y2=50, stroke="black", stroke_dasharray="4 2"),
        polyline(points="0,0 10,10 20,0", fill="none"),
        polygon(points="0,0 10,10 20,0", fill_opacity="0.3"),
        ellipse(cx=50, cy=25, rx=10, ry=5),
        text(tspan("42", dx=2), x=50, y=45, text_anchor="middle", font_size="10"),
        title("Sales by month"),
    ])"#,
    ));
    for tag in ["svg", "defs", "linearGradient", "stop", "g", "rect", "line", "polyline", "polygon", "ellipse", "text", "tspan", "title"] {
        assert!(
            out.contains(&format!("document.createElementNS(\"http://www.w3.org/2000/svg\", \"{tag}\")")),
            "no SVG <{tag}>:\n{out}"
        );
    }
    for attr in ["\"preserveAspectRatio\"", "\"gradientUnits\"", "\"stop-color\"", "\"stroke-dasharray\"", "\"text-anchor\"", "\"fill-opacity\""] {
        assert!(out.contains(attr), "no {attr}:\n{out}");
    }
}

#[test]
fn a_later_element_gives_way_to_a_helper_of_the_same_name() {
    // An app written before 0.19 with a helper called `progress` keeps it: the call is the helper's.
    let source = r#"
def progress(done: int, total: int) -> str:
    return f"{done} of {total}"


@component
def App():
    return p(progress(2, 5))
"#;
    let out = js(source);
    assert!(!out.contains("createElement(\"progress\")"), "{out}");
    assert!(out.contains("progress(2, 5)"), "{out}");
}

#[test]
fn a_later_element_gives_way_to_a_constant_an_import_or_a_callable_prop() {
    js("time = \"9:30\"\n\n@component\ndef App():\n    return p(time)\n");
    let imported = js("from datetime import time\n\n@component\ndef App():\n    return p(str(time(9, 30)))\n");
    assert!(!imported.contains("createElement(\"time\")"), "{imported}");
    let prop = js(r#"
from typing import Callable
from spidder import Element


@component
def Table(rows: list, caption: Callable[[int], Element]):
    return table(caption(len(rows)))
"#);
    assert!(!prop.contains("createElement(\"caption\")"), "the prop is called, not the element made:\n{prop}");
}

#[test]
fn a_loop_variable_or_value_prop_does_not_hide_an_element() {
    // Nothing can call a loop variable or a string, so `line(...)` and `text(...)` stay elements.
    let out = js(r#"
@component
def Chart(points: list, text: str):
    return svg(children=[g(children=[line(x1=0, y1=0, x2=p, y2=p) for p in points]), text(text)])
"#);
    assert!(out.contains("createElementNS(\"http://www.w3.org/2000/svg\", \"text\")"), "{out}");
    let looped = js(&app(r#"ul([li(line) for line in ["a", "b"]])"#));
    assert!(looped.contains("createElement(\"li\")"), "{looped}");
}

#[test]
fn the_first_elements_stay_reserved() {
    rejects("def label() -> str:\n    return \"x\"\n\n@component\ndef App():\n    return p(label())\n", "an HTML element");
}

#[test]
fn draggable_contenteditable_and_spellcheck_are_written_as_true_or_false() {
    let out = js(&app(r#"div(img(src="https://example.com/a.png", alt="", draggable=False), p("x", contenteditable=True), input(spellcheck=False))"#));
    assert!(out.contains(r#".setAttribute("draggable", "false")"#), "{out}");
    assert!(out.contains(r#".setAttribute("contenteditable", "true")"#), "{out}");
    assert!(out.contains(r#".setAttribute("spellcheck", "false")"#), "{out}");
    let live = js("@component\ndef App():\n    on, set_on = state(False)\n    return div(\"x\", draggable=on)\n");
    assert!(live.contains(r#"__rt.truthy(on.get()) ? "true" : "false""#), "{live}");
}

#[test]
fn muted_is_also_set_as_a_property() {
    let out = js(&app(r#"video(src="https://example.com/a.mp4", muted=True, autoplay=True, loop=True)"#));
    assert!(out.contains(".muted = true;"), "{out}");
    let live = js("@component\ndef App():\n    quiet, set_quiet = state(True)\n    return video(src=\"https://example.com/a.mp4\", muted=quiet)\n");
    assert!(live.contains(".muted = __rt.truthy(quiet.get());"), "{live}");
}

#[test]
fn addresses_in_media_frames_posters_and_srcsets_are_put_under_the_apps_folder() {
    let out = js(&app(
        r#"div(video(src="/clip.mp4", poster="/poster.jpg"), iframe(src="/embed.html", title="Embed"), img(src="/a.png", srcset="/a.png 1x, /a@2x.png 2x", alt=""), blockquote("q", cite="/source"))"#,
    ));
    for url in ["/clip.mp4", "/poster.jpg", "/embed.html", "/source"] {
        assert!(out.contains(&format!("__rt.appUrl(\"{url}\")")), "{url} not under the app's folder:\n{out}");
    }
    assert!(out.contains(r#"[__rt.appUrl("/a.png") + " 1x", __rt.appUrl("/a@2x.png") + " 2x"].join(", ")"#), "{out}");
}

#[test]
fn a_javascript_address_is_refused_in_the_new_url_attributes() {
    rejects(&app(r#"iframe(src="javascript:alert(1)", title="x")"#), "javascript:");
    rejects(&app(r#"video(poster="javascript:alert(1)")"#), "javascript:");
}

#[test]
fn a_misspelled_attribute_is_named_with_the_one_meant() {
    rejects(&app(r#"div("x", dragable=True)"#), "`dragable` is not an attribute spidder knows for `div(...)`");
    rejects(&app(r#"div("x", dragable=True)"#), "draggable");
}

#[test]
fn a_void_element_takes_no_children() {
    rejects(&app(r#"br("text")"#), "`br` holds no children");
    rejects(&app(r#"source("x", src="/a.webm")"#), "source(src=");
}

#[test]
fn the_text_group_and_map_elements_of_0_20_are_made() {
    let out = js(&app(
        r##"div(children=[
        p(i("Spidder"), " is a ", b("framework"), u("misspelt"), s("old price"), q("quoted", cite="/source")),
        p(dfn("DOM"), var("x"), samp("Done."), bdi("إيان"), bdo("abc", dir="rtl"), data("Small", value="7")),
        ruby("漢", rp("("), rt("kan"), rp(")")),
        p(del_("was", cite="/why", datetime="2026-12-22"), ins("is")),
        hgroup(h1("Title"), p("Subtitle")),
        search(form(input(type="search", name="q"))),
        menu(li(button("Copy"))),
        img(src="/floor.png", alt="Floor plan", usemap="#floor", crossorigin="anonymous", fetchpriority="high"),
        map_(area(shape="rect", coords="0,0,80,40", href="/north", alt="North"), name="floor"),
    ])"##,
    ));
    for tag in [
        "i", "b", "u", "s", "q", "dfn", "var", "samp", "bdi", "bdo", "data", "ruby", "rp", "rt", "del", "ins", "hgroup", "search",
        "menu", "map", "area",
    ] {
        assert!(out.contains(&format!("document.createElement(\"{tag}\")")), "no <{tag}>:\n{out}");
    }
    assert!(!out.contains("\"del_\"") && !out.contains("\"map_\""), "the Python-only `_` reached the DOM:\n{out}");
    for attr in ["\"usemap\"", "\"crossorigin\"", "\"fetchpriority\"", "\"coords\"", "\"shape\""] {
        assert!(out.contains(attr), "no {attr}:\n{out}");
    }
    for url in ["/source", "/why", "/north"] {
        assert!(out.contains(&format!("__rt.appUrl(\"{url}\")")), "{url} not under the app's folder:\n{out}");
    }
}

#[test]
fn the_svg_elements_of_0_20_are_made_in_the_svg_namespace_with_their_dom_names() {
    let out = js(&app(
        r##"svg(view_box="0 0 100 100", children=[
        defs(children=[
            symbol(path(d="M0 0h10v10z"), id="icon", view_box="0 0 10 10"),
            mask(rect(width=100, height=100, fill="white"), id="hole", mask_units="userSpaceOnUse"),
            pattern(circle(cx=2, cy=2, r=1), id="dots", width=4, height=4, pattern_units="userSpaceOnUse"),
            marker(path(d="M0 0L10 5L0 10z"), id="arrow", marker_width=6, marker_height=6, ref_x=5, ref_y=5, orient="auto"),
            filter_(
                fe_gaussian_blur(in_="SourceAlpha", std_deviation=2, result="blur"),
                fe_offset(in_="blur", dx=1, dy=1, result="moved"),
                fe_flood(flood_color="black", flood_opacity="0.3"),
                fe_composite(in2="moved", operator="in"),
                fe_merge(fe_merge_node(), fe_merge_node(in_="SourceGraphic")),
                id="shadow",
            ),
            filter_(fe_drop_shadow(dx=0, dy=1, std_deviation=1), fe_color_matrix(type="saturate", values="0.5"), id="soft"),
            filter_(fe_turbulence(base_frequency="0.05", num_octaves=2, seed=3), fe_displacement_map(in_="SourceGraphic", scale=4, x_channel_selector="R", y_channel_selector="G"), fe_morphology(operator="dilate", radius=1), fe_blend(mode="multiply"), id="rough"),
            path(d="M10 80 Q 52 10 95 80", id="curve"),
        ]),
        use(href="#icon", x=10, y=10, width=20, height=20),
        image(href="/photo.png", width=50, height=50, preserve_aspect_ratio="xMidYMid slice"),
        line(x1=0, y1=0, x2=50, y2=50, stroke="black", marker_end="url(#arrow)", filter="url(#shadow)", mask="url(#hole)"),
        text(text_path("Along the curve", href="#curve", start_offset="10%")),
        foreign_object(div("HTML inside"), width=100, height=20),
    ])"##,
    ));
    for tag in [
        "symbol", "mask", "pattern", "marker", "filter", "feGaussianBlur", "feOffset", "feFlood", "feComposite", "feMerge",
        "feMergeNode", "feDropShadow", "feColorMatrix", "feTurbulence", "feDisplacementMap", "feMorphology", "feBlend", "use",
        "image", "textPath", "foreignObject",
    ] {
        assert!(
            out.contains(&format!("document.createElementNS(\"http://www.w3.org/2000/svg\", \"{tag}\")")),
            "no SVG <{tag}>:\n{out}"
        );
    }
    // HTML inside a drawing is HTML again.
    assert!(out.contains("document.createElement(\"div\")"), "{out}");
    for attr in [
        "\"maskUnits\"", "\"patternUnits\"", "\"markerWidth\"", "\"refX\"", "\"stdDeviation\"", "\"in\"", "\"in2\"",
        "\"flood-color\"", "\"baseFrequency\"", "\"numOctaves\"", "\"xChannelSelector\"", "\"marker-end\"",
        "\"startOffset\"", "\"filter\"", "\"mask\"",
    ] {
        assert!(out.contains(attr), "no {attr}:\n{out}");
    }
    assert!(out.contains("__rt.appUrl(\"/photo.png\")"), "an SVG picture's address is under the app's folder:\n{out}");
}

#[test]
fn the_elements_of_0_20_give_way_to_the_apps_own_names() {
    // Single letters and words such as `data`, `search` and `image` are names apps already use.
    let out = js(r#"
def search(words: str) -> str:
    return words.strip().lower()


def image(name: str) -> str:
    return f"/images/{name}.png"


@component
def App():
    return div(p(search("  Hello ")), img(src=image("logo"), alt="Logo"))
"#);
    assert!(!out.contains("createElement(\"search\")") && !out.contains("\"image\")"), "{out}");
    js("data = [1, 2, 3]\n\n@component\ndef App():\n    return p(str(len(data)))\n");
    let looped = js(&app(r#"ul([li(str(i)) for i in range(3)])"#));
    assert!(!looped.contains("createElement(\"i\")"), "{looped}");
}

#[test]
fn a_javascript_address_is_refused_in_the_url_attributes_of_0_20() {
    rejects(&app(r#"map_(area(href="javascript:alert(1)", alt="x"), name="m")"#), "javascript:");
    rejects(&app(r#"svg(image(href="javascript:alert(1)"))"#), "javascript:");
    rejects(&app(r#"q("x", cite="javascript:alert(1)")"#), "javascript:");
}

#[test]
fn an_area_takes_no_children() {
    rejects(&app(r#"map_(area("North", href="/north"), name="m")"#), "`area` holds no children");
}

#[test]
fn a_style_dict_that_never_changes_is_css_text() {
    let out = js(&app(r#"p("a", style={"color": "red", "font_size": 20, "marginTop": -4, "line-height": 1.5, "top": 0, "left": None, "--gap": 3})"#));
    assert!(
        out.contains(r#".setAttribute("style", "color: red; font-size: 20px; margin-top: -4px; line-height: 1.5; top: 0; --gap: 3")"#),
        "{out}"
    );
    assert!(!out.contains("styleText"), "a constant dict needs nothing of the runtime:\n{out}");
    // Nothing set: no attribute.
    let out = js(&app(r#"p("a", style={"color": None, "display": False, "margin": ""})"#));
    assert!(!out.contains("\"style\""), "{out}");
}

#[test]
fn a_style_dict_that_can_change_is_read_by_the_runtime() {
    for (style, wanted) in [
        (r#"{"color": color}"#, r#"__rt.effect(() => __rt.attr(__el2, "style", __rt.styleText(({"color": color.get()}))));"#),
        (r#"{"color": "red"} if color else None"#, r#"__rt.styleText("#),
        (r#"{**BASE, "top": 0}"#, r#"__rt.attr(__el2, "style", __rt.styleText(({...BASE, "top": 0})));"#),
        ("BASE", r#"__rt.attr(__el2, "style", __rt.styleText(BASE));"#),
        // It could hold more than one value: the browser says.
        (r#"{"color": "red; top: 0"}"#, r#"__rt.styleText(({"color": "red; top: 0"}))"#),
    ] {
        let out = js(&format!(
            "BASE = {{\"left\": 0}}\n\n@component\ndef App():\n    color, set_color = state(\"red\")\n    return div(p(\"a\", style={style}))\n"
        ));
        assert!(out.contains(wanted), "wanted {wanted} for {style} in:\n{out}");
    }
}

#[test]
fn a_style_that_is_text_is_written_as_before() {
    let out = js(&app(r#"p("a", style="color: red; ")"#));
    assert!(out.contains(r#".setAttribute("style", "color: red; ")"#), "{out}");
    let out = js("@component\ndef App():\n    width, set_width = state(3)\n    return p(\"a\", style=f\"width: {width}%\")\n");
    assert!(out.contains("\"style\"") && !out.contains("styleText"), "{out}");
}
