//! A video's or an audio's playback set from state: `paused`, `current_time`, `volume` and
//! `playback_rate`, and the errors for each out of place. The real DOM side is in
//! tests/browser/playback.html.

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
fn playback_follows_state_once_the_sources_are_in() {
    let out = js(r#"
@component
def Player():
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    level, set_level = state(1.0)
    speed, set_speed = state(1.0)
    return video(
        source(src="/talk.webm", type="video/webm"),
        paused=not playing,
        current_time=at,
        volume=level,
        playback_rate=speed,
        on_play=lambda: set_playing(True),
        on_pause=lambda: set_playing(False),
    )
"#);
    for call in [
        "__rt.effect(() => __rt.mediaPaused(__el1, (!playing.get())));",
        "__rt.effect(() => __rt.mediaSeek(__el1, at.get()));",
        "__rt.effect(() => __rt.mediaVolume(__el1, level.get()));",
        "__rt.effect(() => __rt.mediaSpeed(__el1, speed.get()));",
    ] {
        assert!(out.contains(call), "no {call}:\n{out}");
    }
    let source_in = out.find("__el1.appendChild(__el2)").expect("the source is appended");
    let played = out.find("__rt.mediaPaused").expect("paused is set");
    assert!(source_in < played, "playback is set before the sources are in:\n{out}");
    for attr in ["\"paused\"", "\"current-time\"", "\"current_time\"", "\"playback-rate\""] {
        assert!(!out.contains(&format!("setAttribute({attr}")) && !out.contains(&format!("__rt.attr(__el1, {attr}")), "{attr} written as an attribute:\n{out}");
    }
}

#[test]
fn a_fixed_value_is_set_once() {
    let out = js(r#"@component
def Clip():
    return audio(src="/a.mp3", paused=False, current_time=30, volume=0.5, playback_rate=1.25)
"#);
    for call in [
        "__rt.mediaPaused(__el1, false);",
        "__rt.mediaSeek(__el1, 30);",
        "__rt.mediaVolume(__el1, 0.5);",
        "__rt.mediaSpeed(__el1, 1.25);",
    ] {
        assert!(out.contains(call), "no {call}:\n{out}");
    }
    assert!(!out.contains("__rt.effect(() => __rt.media"), "a fixed value needs no effect:\n{out}");
}

#[test]
fn playback_props_belong_on_a_video_or_an_audio() {
    rejects(
        "@component\ndef App():\n    return div(\"x\", paused=True)\n",
        "`paused` says what a video or an audio is doing, so it belongs on `video(...)` or `audio(...)`, not on `div(...)`",
    );
    rejects("@component\ndef App():\n    return img(src=\"/a.png\", alt=\"\", current_time=3)\n", "not on `img(...)`");
}

#[test]
fn autoplay_and_paused_together_are_refused() {
    rejects(
        "@component\ndef App():\n    return video(src=\"/a.mp4\", autoplay=True, muted=True, paused=False)\n",
        "`autoplay` and `paused` both say whether it plays",
    );
}

#[test]
fn a_misspelled_playback_prop_is_named_with_the_one_meant() {
    rejects("@component\ndef App():\n    return video(src=\"/a.mp4\", current_tme=3)\n", "current_time");
    rejects("@component\ndef App():\n    return video(src=\"/a.mp4\", playback_speed=2)\n", "playback_rate");
}
