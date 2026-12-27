from spidder.testing import Element, Screen, choose, click, fire, press, render

from app import VideoPlayer, chapter_at, clock


def loaded() -> tuple[Screen, Element]:
    """The player, with the video's length known, as once it has loaded."""
    screen = render(VideoPlayer())
    clip = screen.find(css="video")
    fire(clip, "loadedmetadata", duration=20)
    return screen, clip


def position(screen: Screen) -> str:
    """What the seek bar says to a screen reader: the time and the chapter."""
    return screen.find(role="slider", name="Position").attr("aria-valuetext")


def open_chapters(screen: Screen) -> Element:
    click(screen.find(role="button", name="Chapters"))
    return screen.find(css="ol")


def test_clock_and_chapters():
    assert clock(0) == "0:00"
    assert clock(7.9) == "0:07"
    assert clock(65) == "1:05"
    assert chapter_at(0) == 0
    assert chapter_at(4.99) == 0
    assert chapter_at(5) == 1
    assert chapter_at(19) == 3


def test_plays_and_pauses():
    screen, clip = loaded()
    assert clip.paused
    assert screen.has(text="0:00 / 0:20")
    click(screen.find(role="button", name="Play"))
    assert not clip.paused
    click(screen.find(role="button", name="Pause"))
    assert clip.paused
    # A click on the video itself plays it too.
    click(clip)
    assert not clip.paused


def test_follows_the_video():
    screen, clip = loaded()
    fire(clip, "play")
    assert screen.find(role="button", name="Pause")
    fire(clip, "timeupdate", current_time=11.5)
    assert screen.has(text="0:11 / 0:20")
    assert position(screen) == "0:11 of 0:20, Another step"
    # Paused from outside, as a phone does for a call: the button follows.
    fire(clip, "pause")
    assert screen.find(role="button", name="Play")


def test_a_chapter_jumps_and_plays():
    screen, clip = loaded()
    chapters = screen.find(role="button", name="Chapters")
    assert chapters.attr("aria-expanded") == "false"
    open_chapters(screen)
    assert chapters.attr("aria-expanded") == "true"
    click(screen.find(role="button", name="The highest, from 0:15"))
    assert clip.current_time == 15
    assert not clip.paused
    assert position(screen) == "0:15 of 0:20, The highest"
    # Picking one closes the list.
    assert not screen.has(css="ol")


def test_the_list_marks_the_chapter_playing():
    screen, clip = loaded()
    fire(clip, "timeupdate", current_time=11.5)
    chapters = open_chapters(screen)
    assert chapters.find(css="[aria-current]").attr("aria-label") == "Another step, from 0:10"
    assert len(chapters.find_all(role="button")) == 4


def test_escape_or_the_video_closes_the_list():
    screen, clip = loaded()
    chapters = open_chapters(screen)
    press(chapters.find(role="button", name="A low tone, from 0:00"), "Escape")
    assert not screen.has(css="ol")
    assert screen.find(role="button", name="Chapters").focused
    # From the Chapters button itself, as right after opening it.
    open_chapters(screen)
    press(screen.find(role="button", name="Chapters"), "Escape")
    assert not screen.has(css="ol")
    open_chapters(screen)
    # A click on the video closes the list without playing.
    click(clip)
    assert not screen.has(css="ol")
    assert clip.paused


def test_the_close_button_closes_the_list():
    # On a phone there is no Escape key; the list has its own Close button.
    screen, _ = loaded()
    open_chapters(screen)
    click(screen.find(role="button", name="Close chapters"))
    assert not screen.has(css="ol")
    assert screen.find(role="button", name="Chapters").focused


def test_the_seek_bar_moves_it():
    screen, clip = loaded()
    bar = screen.find(role="slider", name="Position")
    assert bar.attr("max") == "20"
    fire(clip, "timeupdate", current_time=6)
    assert bar.value == "6"


def test_keys_on_the_video():
    screen, clip = loaded()
    press(clip, " ")
    assert not clip.paused
    press(clip, "ArrowRight")
    assert clip.current_time == 5
    press(clip, "ArrowLeft")
    press(clip, "ArrowLeft")
    assert clip.current_time == 0
    press(clip, "m")
    assert clip.muted
    assert screen.find(role="button", name="Unmute")
    press(clip, "k")
    assert clip.paused


def test_skipping_stops_at_the_end():
    screen, clip = loaded()
    fire(clip, "timeupdate", current_time=18)
    press(clip, "ArrowRight")
    assert clip.current_time == 20


def test_volume_mute_and_speed():
    screen, clip = loaded()
    assert clip.volume == 0.8
    level = screen.find(role="slider", name="Volume")
    assert level.value == "80"
    click(screen.find(role="button", name="Mute"))
    assert clip.muted
    # Muted, the volume reads 0, as players show it; unmuted, it is back where it was.
    assert level.value == "0"
    click(screen.find(role="button", name="Unmute"))
    assert not clip.muted
    assert level.value == "80"
    choose(screen.find(label="Speed"), "1.5")
    assert clip.playback_rate == 1.5


def test_says_what_went_wrong():
    screen, clip = loaded()
    fire(clip, "error")
    assert screen.find(role="alert").text == "The video can't be played: its file wasn't found, or its format isn't supported."


def test_the_skip_buttons():
    screen, clip = loaded()
    click(screen.find(role="button", name="Forward 5 seconds"))
    click(screen.find(role="button", name="Forward 5 seconds"))
    assert clip.current_time == 10
    assert position(screen) == "0:10 of 0:20, Another step"
    click(screen.find(role="button", name="Back 5 seconds"))
    assert clip.current_time == 5
    assert position(screen) == "0:05 of 0:20, One step up"
