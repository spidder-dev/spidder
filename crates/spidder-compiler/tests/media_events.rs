//! What a video's, an audio's and an image's events give their handlers: the time, the length, the
//! volume, the speed, how far it has loaded, what went wrong, or a loaded image's size. The real DOM
//! side is in tests/browser/media.html.

use spidder_compiler::compile;

fn js(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("should compile:\n{source}\n{}", err.report(source, "app.py")))
}

fn rejects(source: &str, wanted: &str) {
    let err = compile(source).expect_err("should reject");
    let report = err.report(source, "app.py");
    assert!(report.contains(wanted), "wanted {wanted:?} in:\n{report}");
}

#[test]
fn a_media_event_gives_its_value_to_a_lambda_a_setter_or_a_def() {
    let out = js(r#"
@component
def Player():
    at, set_at = state(0.0)
    length, set_length = state(None)
    level, set_level = state(1.0)
    speed, set_speed = state(1.0)
    loaded, set_loaded = state(0.0)

    def seeked(seconds: float):
        set_at(seconds)

    return video(
        src="/talk.mp4",
        on_timeupdate=set_at,
        on_seeked=seeked,
        on_loadedmetadata=lambda seconds: set_length(seconds),
        on_volumechange=lambda volume: set_level(round(volume, 2)),
        on_ratechange=set_speed,
        on_progress=set_loaded,
    )
"#);
    for event in ["timeupdate", "seeked", "loadedmetadata", "volumechange", "ratechange", "progress"] {
        assert!(out.contains(&format!("addEventListener(\"{event}\", (__e) =>")), "{event} gets no value:\n{out}");
    }
    assert!(out.contains("set_at(__rt.media(__e))"), "{out}");
    assert!(out.contains("const seconds = __rt.media(__e)"), "{out}");
    assert!(!out.contains("__rt.value(__e)"), "a media event's value is the media's, not a field's:\n{out}");
}

#[test]
fn an_audio_gives_values_as_a_video_does() {
    let out = js("@component\ndef Song():\n    at, set_at = state(0.0)\n    return audio(src=\"/song.mp3\", on_timeupdate=set_at)\n");
    assert!(out.contains("set_at(__rt.media(__e))"), "{out}");
}

#[test]
fn a_media_error_is_a_sentence_heard_from_its_sources_too() {
    let out = js(r#"
@component
def Player():
    problem, set_problem = state("")
    return video(source(src="/a.webm", type="video/webm"), source(src="/a.mp4", type="video/mp4"), on_error=set_problem)
"#);
    assert!(
        out.contains(r#"addEventListener("error", (__e) => { if (!__rt.mediaFailed(__e)) return; if (set_problem) set_problem(__rt.mediaError(__e)); }, true);"#),
        "the error is heard on the way down, and passed on once the last source fails:\n{out}"
    );
}

#[test]
fn an_error_with_no_parameter_still_waits_for_the_last_source() {
    let out = js("@component\ndef Player():\n    broken, set_broken = state(False)\n    return video(src=\"/a.mp4\", on_error=lambda: set_broken(True))\n");
    assert!(out.contains("if (!__rt.mediaFailed(__e)) return;"), "{out}");
}

#[test]
fn an_image_gives_its_size_once_loaded() {
    let out = js(r#"
@component
def Photo():
    wide, set_wide = state(False)
    return img(src="/photo.jpg", alt="", on_load=lambda size: set_wide(size["width"] > size["height"]))
"#);
    assert!(out.contains("const size = __rt.imageSize(__e)"), "{out}");
}

#[test]
fn events_without_a_value_still_take_no_parameter() {
    // An image's error says nothing more than that it failed; a div has no time.
    rejects(
        "@component\ndef Photo():\n    x, set_x = state(\"\")\n    return img(src=\"/a.png\", alt=\"\", on_error=lambda why: set_x(why))\n",
        "`on_error` does not give a value",
    );
    rejects(
        "@component\ndef Box():\n    x, set_x = state(0.0)\n    return div(\"x\", on_timeupdate=lambda t: set_x(t))\n",
        "and `on_drop` (the files dropped)\n",
    );
    rejects(
        "@component\ndef Player():\n    x, set_x = state(False)\n    return video(src=\"/a.mp4\", on_ended=lambda why: set_x(True))\n",
        "`on_ended` does not give a value",
    );
    rejects(
        "@component\ndef Player():\n    x, set_x = state(False)\n    return video(src=\"/a.mp4\", on_ended=lambda why: set_x(True))\n",
        "on a video or an audio, `on_timeupdate`",
    );
}

#[test]
fn other_events_compile_as_before() {
    let out = js("@component\ndef Form():\n    name, set_name = state(\"\")\n    return input(value=name, on_input=set_name)\n");
    assert!(out.contains("set_name(__rt.value(__e))"), "{out}");
    let ended = js("@component\ndef Player():\n    done, set_done = state(False)\n    return video(src=\"/a.mp4\", on_ended=lambda: set_done(True))\n");
    assert!(ended.contains(r#"addEventListener("ended", () => set_done(true));"#), "{ended}");
}
