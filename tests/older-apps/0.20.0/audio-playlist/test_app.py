from spidder.testing import Element, Screen, click, fire, render

from app import AudioPlaylist, clock


def player(screen: Screen) -> Element:
    """The audio of the track playing: a new element for each track."""
    return screen.find(css="audio")


def loaded(screen: Screen, seconds: float) -> Element:
    sound = player(screen)
    fire(sound, "loadedmetadata", duration=seconds)
    return sound


def test_clock():
    assert clock(0) == "0:00"
    assert clock(12.9) == "0:12"
    assert clock(75) == "1:15"


def test_plays_the_first_track():
    screen = render(AudioPlaylist())
    sound = loaded(screen, 12)
    assert sound.paused
    assert screen.has(text="Morning")
    assert screen.has(text="0:00 / 0:12")
    click(screen.find(role="button", name="Play"))
    assert not sound.paused
    assert screen.has(text="Now playing")
    fire(sound, "timeupdate", current_time=4)
    assert screen.has(text="0:04 / 0:12")


def test_a_track_in_the_list_plays():
    screen = render(AudioPlaylist())
    click(screen.find(role="button", name="Pulse, 0:10"))
    sound = loaded(screen, 10)
    assert sound.attr("src").endswith("/pulse.mp3")
    assert not sound.paused
    assert sound.current_time == 0
    assert screen.find(css="[aria-current]").attr("aria-label") == "Pulse, 0:10"
    assert screen.has(text="E, A, B and G sharp · track 3 of 3")


def test_the_next_track_starts_when_one_ends():
    screen = render(AudioPlaylist())
    click(screen.find(role="button", name="Play"))
    fire(loaded(screen, 12), "ended")
    sound = loaded(screen, 15)
    assert sound.attr("src").endswith("/drift.mp3")
    assert not sound.paused
    assert screen.has(text="0:00 / 0:15")


def test_the_list_stops_at_its_end():
    screen = render(AudioPlaylist())
    click(screen.find(role="button", name="Pulse, 0:10"))
    assert screen.find(role="button", name="Next").disabled
    fire(loaded(screen, 10), "ended")
    # Back on the first track, ready to play the list again.
    sound = player(screen)
    assert sound.attr("src").endswith("/morning.mp3")
    assert sound.paused
    assert screen.find(role="button", name="Play")


def test_repeat_goes_round():
    screen = render(AudioPlaylist())
    click(screen.find(role="switch", name="Repeat"))
    click(screen.find(role="button", name="Pulse, 0:10"))
    assert not screen.find(role="button", name="Next").disabled
    fire(loaded(screen, 10), "ended")
    sound = player(screen)
    assert sound.attr("src").endswith("/morning.mp3")
    assert not sound.paused


def test_previous_restarts_then_goes_back():
    screen = render(AudioPlaylist())
    click(screen.find(role="button", name="Drift, 0:15"))
    sound = loaded(screen, 15)
    fire(sound, "timeupdate", current_time=9)
    click(screen.find(role="button", name="Previous"))
    # Nine seconds in, Previous goes to the start of this track.
    assert sound.current_time == 0
    assert sound.attr("src").endswith("/drift.mp3")
    # At the start, it goes to the track before.
    click(screen.find(role="button", name="Previous"))
    assert player(screen).attr("src").endswith("/morning.mp3")


def test_volume():
    screen = render(AudioPlaylist())
    sound = loaded(screen, 12)
    assert sound.volume == 0.8


def test_says_what_went_wrong():
    screen = render(AudioPlaylist())
    fire(player(screen), "error")
    assert screen.find(role="alert").text == "The audio can't be played: its file wasn't found, or its format isn't supported."
