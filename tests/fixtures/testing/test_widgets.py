"""Tests that must pass: tests/browser/testing.html runs them."""

from spidder.testing import render, click, fill, choose, check, press, submit, pick, fire, scroll, mock_fetch, calls, wait, Screen, Element
from widgets import Counter, Visits, Todos, Settings, Later, RemoteTodos, Pages, Photos, Import, NameForm, Toast, Ticker, Player, Photo, Remote, Jukebox, Scroller, LongList, Revenue, Themed, ThemedByHelpers, ThemeSwitch, Alerts, Formats, Orders, OpenOrders, LinkedOrders, HiddenOrders, ChartedOrders, PickedOrders, Customers, Draft, Chat, Invite


def money(cents):
    return f"${cents / 100:.2f}"


# Helpers that act on the page wait too, so a test can share its steps.
def plus(screen: Screen) -> Element:
    return screen.find(role="button", name="+")


def add(screen, text):
    fill(screen.find(label="New todo"), text)
    submit(screen.find(text="Add"))


def add_all(screen, texts):
    for text in texts:
        add(screen, text)


def names(screen):
    return [item.text for item in screen.find_all(role="listitem")]


def expect_left(screen, n):
    assert screen.find(css=".left").text == f"{n} left"


def test_counts_up():
    screen = render(Counter(start=1))
    click(screen.find(text="+"))
    click(screen.find(role="button", name="+"))
    assert screen.find(role="status").text == "3"


def test_reads_what_the_page_shows():
    screen = render(Counter())
    minus = screen.find(text="-")
    assert minus.disabled
    assert minus.tag == "button"
    assert not screen.find(text="+").disabled
    assert screen.has(text="+") and not screen.has(text="Nothing like this")
    assert len(screen.find_all(role="button")) == 2
    assert screen.find(text="0") == screen.find(role="status")
    assert screen.find(text="+") != minus


def test_shared_state_starts_fresh():
    screen = render(Visits())
    click(screen.find(role="button"))
    click(screen.find(role="button"))
    assert screen.find(role="button").text == "Visits: 2"


def test_shared_state_starts_fresh_again():
    screen = render(Visits())
    assert screen.find(role="button").text == "Visits: 0"


def test_fills_and_sends_a_form():
    screen = render(Todos(start=["Milk"]))
    fill(screen.find(label="New todo"), "Eggs")
    press(screen.find(label="New todo"), "Enter")
    fill(screen.find(role="textbox"), "Tea")
    submit(screen.find(text="Add"))
    items = screen.find_all(role="listitem")
    assert [item.find(css="button").attr("aria-label") for item in items] == ["Remove Milk", "Remove Eggs", "Remove Tea"]
    assert screen.find(css=".left").text == "3 left"
    assert screen.find(label="New todo").value == ""


def test_finds_inside_an_element():
    screen = render(Todos(start=["Milk", "Eggs"]))
    eggs = screen.find(text="Eggs")
    assert eggs.tag == "li"
    click(eggs.find(role="button"))
    assert not screen.has(text="Eggs")
    assert screen.find(role="list").text == "Milk×"


def test_chooses_and_checks():
    screen = render(Settings())
    choose(screen.find(label="Size"), "Large")
    check(screen.find(label="Send news"))
    assert screen.find(css=".summary").text == "size=l news=True"
    check(screen.find(label="Send news"), False)
    choose(screen.find(label="Size"), "s")
    assert screen.find(css=".summary").text == "size=s news=False"


def test_a_select_offers_its_options():
    screen = render(Settings())
    sizes = screen.find(label="Size")
    # Found while the select is closed, all but the hidden one.
    assert [size.text for size in sizes.find_all(css="option")] == ["Small", "Medium", "Large"]
    assert screen.find(role="option", name="Large").attr("value") == "l"
    assert screen.find(text="Medium").tag == "option"
    assert not screen.has(text="Huge")
    assert screen.find(label="Send news").checked == False
    assert screen.find(text="Help").classes == ["help", "small"]
    assert screen.find(text="Help").attr("title") == "help"
    assert screen.find(text="Help").attr("lang") is None


def test_waits_for_what_comes_later():
    screen = render(Later())
    assert screen.find(text="Saved").tag == "p"


def test_plain_python():
    total = 0
    for cents in [150, 250]:
        total += cents
    assert money(total) == "$4.00"
    assert {"a": [1, 2]} == {"a": [1, 2]}
    assert 3 in [1, 2, 3]


def test_shares_steps_in_helpers():
    screen = render(Todos(start=[]))
    add_all(screen, ["Milk", "Eggs"])
    expect_left(screen, 2)
    assert names(screen) == ["Milk×", "Eggs×"]
    assert [money(cents) for cents in [5, 10]] == ["$0.05", "$0.10"]
    click(plus(render(Counter())))


def test_shows_what_the_server_sends():
    mock_fetch("/api/todos", json=[{"id": 1, "text": "Milk"}, {"id": 2, "text": "Eggs"}])
    screen = render(RemoteTodos())
    assert screen.find(css=".count").text == "2 todos"
    assert [item.text for item in screen.find_all(role="listitem")] == ["Milk", "Eggs"]


def test_sends_what_was_typed():
    mock_fetch("/api/todos", json=[])
    saved = mock_fetch("/api/todos", method="POST", json={"id": 1}, status=201)
    screen = render(RemoteTodos())
    assert screen.find(css=".count").text == "No todos"
    # Mocked again: the newest answers, so the reload after saving shows it.
    mock_fetch("/api/todos", json=[{"id": 1, "text": "Milk"}])
    fill(screen.find(label="New todo"), "Milk")
    submit(screen.find(text="Add"))
    assert screen.find(css=".count").text == "1 todos"
    assert screen.find(label="New todo").value == ""
    assert len(saved.requests) == 1
    assert saved.requests[0].method == "POST"
    assert saved.requests[0].url == "/api/todos"
    assert saved.requests[0].json == {"text": "Milk", "done": False}
    assert saved.requests[0].headers["Content-Type"] == "application/json"


def test_shows_loading_then_the_answer():
    mock_fetch("/api/todos", json=[], delay=0.2)
    screen = render(RemoteTodos())
    assert screen.has(text="Loading...")
    assert screen.find(text="No todos").tag == "p"
    # `... if todos else []` shows no rows, not the text "[]".
    assert screen.find(css="ul").text == ""


def test_shows_what_the_server_could_not_do():
    mock_fetch("/api/todos", status=500)
    mock_fetch("/api/todos", method="POST", status=422)
    screen = render(RemoteTodos())
    assert screen.find(role="alert").text == "Could not load: 500 Internal Server Error"
    submit(screen.find(text="Add"))
    assert screen.find(css=".add-error").text == "Could not add: 422 Unprocessable Content"


def test_shows_what_the_server_said():
    mock_fetch("/api/todos", status=503, json={"detail": "Down for upkeep until 10:00."})
    mock_fetch("/api/todos", method="POST", status=409, text="That todo is already on the list.")
    screen = render(RemoteTodos())
    assert screen.find(role="alert").text == "Could not load: 503 Service Unavailable: Down for upkeep until 10:00."
    submit(screen.find(text="Add"))
    assert screen.find(css=".add-error").text == "Could not add: 409 Conflict: That todo is already on the list."


def test_opens_at_a_path():
    screen = render(Pages(), url="/users/ada?tab=posts")
    assert screen.find(role="heading").text == "User ada"
    assert screen.title == "User ada"
    assert screen.has(text="tab posts")
    click(screen.find(text="Back home"))
    assert screen.url == "/"
    assert screen.find(role="heading").text == "Home"
    assert screen.title != "User ada"
    click(screen.find(role="link", name="Ada"))
    assert screen.url == "/users/ada"
    assert screen.find(role="heading").text == "User ada"
    assert screen.has(text="tab about")


def test_opens_at_the_root():
    screen = render(Pages())
    assert screen.url == "/"
    assert screen.find(role="heading").text == "Home"
    assert render(Pages(), url="/nowhere").find(role="heading").text == "No such page"


def test_starts_light_unless_told():
    screen = render(Themed())
    assert screen.find(css=".shown").text == "Showing light"
    assert screen.find(css=".chose").text == "Chose light"
    click(screen.find(text="Dark"))
    assert screen.find(css=".shown").text == "Showing dark"
    assert screen.find(css=".chose").text == "Chose dark"
    assert screen.has(text="Light")
    # "auto" is the choice; what shows is the device's.
    click(screen.find(text="Device"))
    assert screen.find(css=".chose").text == "Chose auto"


def test_starts_dark_when_told():
    screen = render(Themed(), theme="dark")
    assert screen.find(css=".shown").text == "Showing dark"
    assert screen.find(css=".chose").text == "Chose dark"
    click(screen.find(text="Light"))
    assert screen.find(css=".shown").text == "Showing light"


def test_helpers_that_read_the_theme_follow_it():
    screen = render(ThemedByHelpers())
    assert screen.find(css=".word").text == "Day"
    click(screen.find(text="Dark"))
    assert screen.find(css=".word").text == "Night"
    assert screen.find(css=".line").text == "It is Night"
    assert screen.find(css=".dark").text == "dark=on"
    click(screen.find(text="Light"))
    assert screen.find(css=".line").text == "It is Day"


def test_theme_toggle_turns_the_page_dark():
    screen = render(ThemeSwitch())
    toggle = screen.find(role="button", name="Dark theme")
    assert toggle.attr("aria-pressed") == "false"
    assert toggle.attr("title") == "Switch to dark"
    click(toggle)
    assert screen.find(css=".shown").text == "Showing dark"
    assert toggle.attr("aria-pressed") == "true"
    assert toggle.attr("title") == "Switch to light"
    click(toggle)
    assert screen.find(css=".shown").text == "Showing light"


def test_finds_and_ticks_a_switch_by_its_label():
    screen = render(Alerts())
    alerts = screen.find(label="Alerts")
    assert alerts.attr("role") == "switch"
    assert not alerts.checked
    check(alerts)
    assert alerts.checked
    assert screen.find(css=".alerts").text == "alerts=True"
    check(alerts)
    assert screen.find(css=".alerts").text == "alerts=True"
    check(alerts, False)
    assert not alerts.checked
    assert screen.find(css=".alerts").text == "alerts=False"


def test_picks_and_uploads_files():
    sent = mock_fetch("/api/photos", method="POST", json={"saved": 1})
    screen = render(Photos())
    pick(screen.find(label="Photos"), "beach.png", "notes.txt")
    assert [item.text for item in screen.find_all(role="listitem")] == ["beach.png image/png", "notes.txt text/plain"]
    click(screen.find(text="Upload"))
    assert screen.find(css=".progress").text == "100% 1"
    assert sent.requests[0].form == {"album": "trip", "photo": "beach.png"}
    assert sent.requests[0].files == ["beach.png"]


def test_reads_a_picked_file():
    screen = render(Import())
    assert screen.find(css=".text").text == "Nothing"
    pick(screen.find(label="Notes"), "notes.txt")
    assert screen.find(css=".text").text == "notes.txt"


def test_records_what_a_component_calls_back():
    saved = calls()
    cancelled = calls()
    screen = render(NameForm(on_save=saved, on_cancel=cancelled))
    assert saved.calls == []
    fill(screen.find(label="Name"), "Ada")
    click(screen.find(role="button", name="Save"))
    assert saved.calls == [["Ada"]]
    click(screen.find(role="button", name="Cancel"))
    click(screen.find(role="button", name="Cancel"))
    assert cancelled.calls == [[], []]
    assert len(saved.calls) == 1


def test_waits_for_a_timer():
    screen = render(Toast())
    assert screen.find(role="status").text == "Saved"
    wait(2.9)
    assert screen.has(text="Saved")
    wait(0.1)
    assert not screen.has(text="Saved")


def test_waits_for_what_repeats():
    screen = render(Ticker())
    assert screen.find(role="timer").text == "0"
    wait(3)
    assert screen.find(role="timer").text == "3"
    wait(0.5)
    wait(0.5)
    assert screen.find(role="timer").text == "4"
    wait(0)
    assert screen.find(role="timer").text == "4"


def test_waits_for_a_slow_server():
    mock_fetch("/api/todos", json=[], delay=5)
    screen = render(RemoteTodos())
    assert screen.has(text="Loading...")
    wait(5)
    assert screen.has(text="No todos")


def test_an_answer_takes_the_time_it_says():
    mock_fetch("/api/todos", json=[], delay=0.3)
    screen = render(RemoteTodos())
    wait(0.2)
    assert screen.has(text="Loading...")
    wait(0.1)
    assert screen.has(text="No todos")
    # One answer after another: what was sent, then the list again.
    mock_fetch("/api/todos", method="POST", json={}, delay=0.2)
    mock_fetch("/api/todos", json=[{"id": 1, "text": "Milk"}], delay=0.2)
    submit(screen.find(text="Add"))
    wait(0.3)
    assert not screen.has(text="Milk")
    wait(0.1)
    assert screen.has(text="Milk")


def test_a_video_does_what_fire_says():
    screen = render(Player(src="/talk.mp4"))
    talk = screen.find(css="video")
    assert talk.paused and talk.current_time == 0 and talk.duration is None
    assert screen.find(css=".time").text == "0:00 / ?:??"
    fire(talk, "loadedmetadata", duration=95)
    fire(talk, "play")
    assert not talk.paused
    assert screen.find(role="status").text == "Playing"
    fire(talk, "timeupdate", current_time=61.5)
    assert talk.current_time == 61.5
    assert screen.find(css=".time").text == "1:01 / 1:35"
    # At the end it says where it is and pauses, as a browser's does, so
    # on_timeupdate and on_pause hear it too.
    fire(talk, "ended")
    assert talk.paused and talk.current_time == 95
    assert screen.find(css=".time").text == "1:35 / 1:35"
    assert screen.find(role="status").text == "Paused"
    assert screen.has(text="Finished")


def test_a_video_reports_its_volume_speed_and_errors():
    screen = render(Player(src="/talk.mp4"))
    talk = screen.find(css="video")
    assert talk.volume == 1 and not talk.muted and talk.playback_rate == 1
    fire(talk, "volumechange", volume=0.25, muted=True)
    assert talk.volume == 0.25 and talk.muted
    assert screen.find(css=".volume").text == "Volume 25%"
    fire(talk, "ratechange", playback_rate=1.5)
    assert talk.playback_rate == 1.5
    fire(talk, "error")
    assert screen.find(role="alert").text == "The video can't be played: its file wasn't found, or its format isn't supported."


def test_an_image_loads_when_fire_says():
    screen = render(Photo(src="/photo.jpg"))
    photo = screen.find(role="img", name="A photo")
    assert screen.find(css=".size").text == "Loading"
    fire(photo, "load", width=800, height=600)
    assert screen.find(css=".size").text == "800 by 600"
    fire(photo, "error")
    assert screen.find(role="alert").text == "Couldn't load the photo"


def test_the_app_plays_pauses_and_seeks():
    screen = render(Remote())
    talk = screen.find(css="video")
    assert talk.paused
    click(screen.find(text="Play"))
    assert not talk.paused
    click(screen.find(text="Skip"))
    assert talk.current_time == 10
    click(screen.find(text="Pause"))
    assert talk.paused
    assert screen.find(css=".heard").text == "play seeked pause"


def test_finds_an_audio_with_no_controls():
    screen = render(Jukebox())
    song = screen.find(css="audio")
    # Not seen, yet found, so a test can say what it does.
    assert not song.visible
    click(screen.find(role="button", name="Play"))
    assert not song.paused
    fire(song, "timeupdate", current_time=42)
    assert screen.find(css=".at").text == "42 s"
    assert screen.find(text="Pause")


def rows(screen: Screen) -> list:
    return [row.text for row in screen.find_all(role="listitem")]


def test_scrolls_a_virtual_list():
    screen = render(LongList())
    assert "Row 0" in rows(screen) and "Row 500" not in rows(screen)
    scroll(screen.find(role="list", name="Rows"), 500 * 40)
    assert "Row 500" in rows(screen) and "Row 0" not in rows(screen)
    assert len(rows(screen)) < 20


def test_scrolls_a_box():
    screen = render(Scroller())
    box = screen.find(css=".box")
    scroll(box, 300)
    assert screen.find(css=".down").text == "300 down"
    # Heard once, as in a browser, however long the test goes on.
    wait(1)
    assert screen.find(css=".heard").text == "heard 1"
    # Past the bottom, it stops there: 1,000 px held in 100 px.
    scroll(box, 5000)
    assert screen.find(css=".down").text == "900 down"
    # Already there, it doesn't move, and hears nothing.
    scroll(box, 900)
    assert screen.find(css=".heard").text == "heard 2"


def test_reads_a_chart():
    screen = render(Revenue())
    bars = screen.find(role="group", name="Revenue: 3 bars. The arrow keys read each one.")
    press(bars, "End")
    assert screen.find(text="Dec: $9,800")
    press(bars, "ArrowLeft")
    assert screen.find(text="Nov: $15,100")
    click(screen.find(role="button", name="Table"))
    assert screen.find(role="table", name="Revenue").find(text="$12,400")


def test_calls_functions_kept_in_dicts():
    screen = render(Formats())
    assert [row.text for row in screen.find_all(css=".row")] == ["$5.00", "5%"]
    assert [cell.text for cell in screen.find_all(css=".cell")] == ["$1,200.00", "1200%", "1200"]
    # The lambda reads the state, so what it shows follows it.
    click(screen.find(role="button", name="Points"))
    assert [row.text for row in screen.find_all(css=".row")] == ["$5.00", "5 pts"]
    assert [cell.text for cell in screen.find_all(css=".cell")] == ["$1,200.00", "1200 pts", "1200"]


def test_a_data_table_asks_for_a_page_at_a_time():
    columns = [{"key": "date", "label": "Date", "type": "date"}, {"key": "total", "label": "Total", "type": "number"}]
    page = {"total": 3, "page": 1, "size": 2, "download": 100, "columns": columns}
    first = mock_fetch("/api/orders", json={**page, "rows": [{"date": "2026-12-24", "total": 1200}, {"date": None, "total": 5}]})
    screen = render(Orders())
    table = screen.find(role="table", name="Orders")
    assert table.find(text="24 Dec 2026")
    assert table.find(text="$1,200.00")
    assert table.find(text="–")
    assert screen.find(css="[role=status]").text == "Showing 1–2 of 3"
    assert [request.url for request in first.requests] == ["/api/orders?size=2&page=1"]
    # A header asks the server for its order, and the page starts again.
    sorted_page = mock_fetch("/api/orders", json={**page, "rows": [{"date": None, "total": 5}, {"date": "2026-12-24", "total": 1200}]})
    click(screen.find(role="button", name="Total"))
    assert table.find_all(css="tbody tr")[0].find(text="$5.00")
    assert "sort=total" in sorted_page.requests[0].url
    assert screen.find(role="button", name="Download")


def test_a_data_table_filters_and_adds_up_on_the_server():
    columns = [{"key": "status", "label": "Status", "type": "text"}, {"key": "total", "label": "Total", "type": "number"}]
    page = {"rows": [{"status": "Open", "total": 5}], "page": 1, "size": 2, "columns": columns}
    mock_fetch("/api/orders", json={**page, "total": 3, "totals": {"total": 1205}})
    screen = render(OpenOrders())
    # The sum of every row that matches, under its column and in its format.
    assert [cell.text for cell in screen.find_all(css="tfoot th, tfoot td")] == ["Total", "$1,205.00"]
    click(screen.find(role="button", name="Filters"))
    asked = mock_fetch("/api/orders", json={**page, "total": 1, "totals": {"total": 5}})
    click(screen.find(role="group", name="Status").find(role="button", name="No value"))
    fill(screen.find(label="Total from"), "2.5")
    wait(0.3)
    assert asked.requests[-1].url == "/api/orders?size=2&filters=%7B%22status%22%3A%20%5Bnull%5D%2C%20%22total%22%3A%20%7B%22min%22%3A%202.5%7D%7D&page=1"
    assert screen.has(role="button", name="Filters (2)")
    assert screen.find(css="tfoot td").text == "$5.00"


def test_a_data_table_keeps_its_view_in_the_link():
    columns = [{"key": "status", "label": "Status", "type": "text"}, {"key": "total", "label": "Total", "type": "number"}]
    asked = mock_fetch("/api/orders", json={"rows": [{"status": "Open", "total": 5}], "total": 9, "page": 3, "size": 2, "columns": columns})
    # A status that isn't a choice, and a number that isn't one, are left out.
    screen = render(LinkedOrders(), url="/orders?tab=all&status=none,Lost&total=2.5..x&sort=total&dir=desc&page=3")
    assert asked.requests[-1].url == "/api/orders?size=2&sort=total&dir=desc&filters=%7B%22status%22%3A%20%5Bnull%5D%2C%20%22total%22%3A%20%7B%22min%22%3A%202.5%7D%7D&page=3"
    # Another order starts at the first page, and what isn't the table's stays.
    click(screen.find(role="button", name="Status"))
    assert asked.requests[-1].url.endswith("&page=1") and "sort=status&dir=asc" in asked.requests[-1].url
    click(screen.find(role="button", name="Filters (2)"))
    click(screen.find(role="button", name="Clear filters"))
    assert asked.requests[-1].url == "/api/orders?size=2&sort=status&dir=asc&page=1"


def test_a_data_table_hides_columns():
    columns = [{"key": "order", "label": "Order", "type": "text"}, {"key": "email", "label": "Email", "type": "text"}]
    asked = mock_fetch("/api/orders", json={"rows": [{"order": "S-1", "email": "ada@x.example"}], "total": 1, "page": 1, "size": 2, "columns": columns})
    screen = render(HiddenOrders(), url="/orders?search=ada")
    # A search goes by the columns that show.
    assert asked.requests[-1].url == "/api/orders?size=2&search=ada&hide=email&page=1"
    assert not screen.has(text="ada@x.example")
    click(screen.find(role="button", name="Columns (1 of 2)"))
    shown = screen.find(role="group", name="Columns that show")
    # The last one can't be hidden, until another shows.
    assert shown.find(role="button", name="Order").disabled
    click(shown.find(role="button", name="Email"))
    assert asked.requests[-1].url == "/api/orders?size=2&search=ada&page=1"
    assert screen.has(text="ada@x.example") and screen.has(role="button", name="Columns")
    click(shown.find(role="button", name="Order"))
    assert [head.text for head in screen.find_all(css="thead th")] == ["Email"]
    # Without a search, nothing is asked for.
    fill(screen.find(role="searchbox"), "")
    wait(0.3)
    before = len(asked.requests)
    click(shown.find(role="button", name="Order"))
    assert screen.has(text="S-1") and len(asked.requests) == before


def test_a_chart_and_a_data_table():
    columns = [{"key": "status", "label": "Status", "type": "text"}, {"key": "total", "label": "Total", "type": "number"}]
    bars = {"rows": [{"x": "Paid", "y": 90}, {"x": "Open", "y": 30}], "total": 2, "columns": columns}
    rows = {"rows": [{"status": "Open", "total": 30}], "total": 1, "page": 1, "size": 2, "columns": columns}
    # One answer for both, since they share an address.
    asked = mock_fetch("/api/orders", json={**rows, "rows": [{**bar, **rows["rows"][0]} for bar in bars["rows"]]})
    screen = render(ChartedOrders(), url="/orders")
    chart = screen.find(role="group", name="By status: 2 bars. The arrow keys go from one to the next, and Enter picks it.")
    before = len(asked.requests)
    click(chart.find(role="button", name="Open: 30"))
    # Only the table asks again. The chart keeps its other bar.
    assert [one.url for one in asked.requests[before:]] == ["/api/orders?size=2&filters=%7B%22status%22%3A%20%5B%22Open%22%5D%7D&page=1"]
    assert chart.find(role="button", name="Open: 30").attr("aria-pressed") == "true"
    assert chart.find(role="button", name="Paid: 90").attr("aria-pressed") == "false"
    # A search narrows both.
    fill(screen.find(role="searchbox"), "ada")
    wait(0.3)
    asks = [one.url for one in asked.requests]
    assert "/api/orders?format=chart&x=status&y=total&view=search%3Dada" in asks
    click(screen.find(role="button", name="Clear"))
    assert asked.requests[-1].url == "/api/orders?size=2&search=ada&page=1"


def test_a_data_table_sends_the_picked_rows():
    page = {"rows": [{"order": "S-1"}, {"order": "S-2"}], "total": 5, "page": 1, "size": 2, "columns": [{"key": "order", "label": "Order", "type": "text"}], "pick_all": 10000}
    asked = mock_fetch("/api/orders", json=page)
    paid = mock_fetch("/api/orders/paid", method="POST", status=409, json={"detail": "S-3 is already paid"})
    screen = render(PickedOrders())
    click(screen.find(role="checkbox", name="Pick S-2"))
    assert screen.find(role="checkbox", name="Pick every row on this page").attr("aria-checked") == "mixed"
    click(screen.find(role="checkbox", name="Pick S-1"))
    mock_fetch("/api/orders", json={"keys": ["S-1", "S-2", "S-3"]})
    click(screen.find(role="button", name="Pick all 5"))
    # Refused: the reason, and the rows stay picked.
    click(screen.find(role="button", name="Mark as paid"))
    assert screen.find(role="alert").text == "That didn't work: S-3 is already paid"
    assert paid.requests[0].json == ["S-2", "S-1", "S-3"]
    # It asks first, and then the rows load again with none picked.
    deleted = mock_fetch("/api/orders/delete", method="POST", json=None)
    asked = mock_fetch("/api/orders", json=page)
    click(screen.find(role="button", name="Delete"))
    assert screen.find(role="button", name="Cancel").focused and not deleted.requests
    click(screen.find(role="button", name="Delete"))
    screen.find(text="Delete: done for 3 rows", css="p:not([role])")
    assert len(asked.requests) == 1
    assert screen.find(role="checkbox", name="Pick S-1").attr("aria-checked") == "false"


def test_a_data_table_draws_small_charts():
    columns = [{"key": "sales", "label": "Sales", "type": "numbers"}, {"key": "stock", "label": "Stock", "type": "number"}]
    rows = [{"sales": [40, None, 10], "stock": 14}, {"sales": None, "stock": None}]
    mock_fetch("/api/customers", json={"rows": rows, "total": 2, "page": 1, "size": 2, "columns": columns})
    screen = render(Customers())
    assert screen.find(role="img").attr("aria-label") == "From $40.00 to $10.00, highest $40.00, lowest $10.00"
    # From zero, with a gap where a value is missing.
    assert screen.find_all(css="tbody path")[1].attr("d").count("M") == 2
    assert [cell.text for cell in screen.find_all(css="tbody td")] == ["", "14%", "–", "–"]
    # The server can't sort by a list, so its header isn't a button.
    assert not screen.has(role="button", name="Sales")
    assert screen.has(role="button", name="Stock")


def test_a_draft_is_remembered():
    screen = render(Draft())
    assert screen.has(text="nothing kept")
    fill(screen.find(label="Draft"), "Dear Ada")
    assert render(Draft()).find(label="Draft").value == "Dear Ada"


def test_a_draft_is_not_remembered_from_another_test():
    assert render(Draft()).has(text="nothing kept")


def test_reads_a_streamed_answer():
    mock_fetch("/api/log", text="line 1\nline 2")
    mock_fetch("/api/chat", method="POST", text="Because.", delay=2)
    screen = render(Chat())
    assert screen.find(css=".log").text == "Done: line 1 line 2"
    click(screen.find(text="Ask"))
    assert screen.find(role="status").text == "Thinking..."
    wait(2)
    assert screen.find(css=".message").text == "Because."
    assert not screen.has(role="status")
    # Stopped: no message, and no error.
    click(screen.find(text="Ask"))
    click(screen.find(text="Stop"))
    wait(3)
    assert len(screen.find_all(css=".message")) == 1
    assert not screen.has(role="alert")


def test_a_streamed_answer_can_be_empty_or_refused():
    mock_fetch("/api/log")
    mock_fetch("/api/chat", method="POST", status=429, json={"detail": "Try again in a minute."})
    screen = render(Chat())
    assert screen.find(css=".log").text == "Done:"
    click(screen.find(text="Ask"))
    assert screen.find(role="alert").text == "429 Too Many Requests: Try again in a minute."


def test_reads_streamed_records():
    mock_fetch("/api/log")
    mock_fetch("/api/import", method="POST", text='{"done": 50, "total": 120}\n{"done": 120, "total": 120}\n')
    screen = render(Chat())
    click(screen.find(text="Import"))
    assert screen.find(css=".done").text == "120 of 120"
    # A server that fails half-way often says so in words.
    mock_fetch("/api/import", method="POST", text='{"done": 50, "total": 120}\nInternal Server Error')
    click(screen.find(text="Import"))
    assert screen.find(css=".import-error").text == "Line 2 of the answer is not JSON"
    assert screen.find(css=".done").text == "50 of 120"


def test_an_answer_comes_in_pieces():
    mock_fetch("/api/log", pieces=["line 1\n", "line 2"], every=10)
    mock_fetch("/api/chat", method="POST", pieces=["Hel", "lo ", "there"], delay=1, every=0.5)
    screen = render(Chat())
    # The first is there at once, and the rest doesn't come by itself.
    assert screen.find(css=".log").text == "Running: line 1"
    click(screen.find(text="Ask"))
    answer = screen.find(css=".answer")
    assert answer.text == ""
    wait(1)
    assert answer.text == "Hel"
    wait(0.4)
    assert answer.text == "Hel"
    wait(0.1)
    assert answer.text == "Hello"
    assert screen.has(role="status") and not screen.has(css=".message")
    # A find waits for what a later piece brings.
    assert screen.find(text="Hello there", css=".message")
    assert not screen.has(role="status")
    wait(10)
    assert screen.find(css=".log").text == "Done: line 1 line 2"


def test_stops_an_answer_part_way():
    mock_fetch("/api/log")
    asked = mock_fetch("/api/chat", method="POST", pieces=["One ", "two ", "three"], every=1)
    screen = render(Chat())
    click(screen.find(text="Ask"))
    wait(1)
    click(screen.find(text="Stop"))
    wait(5)
    assert screen.find(css=".answer").text == "One two"
    assert not screen.has(css=".message") and not screen.has(role="alert")
    # Asked again, it comes from the start.
    click(screen.find(text="Ask"))
    assert screen.find(css=".answer").text == "One"
    wait(2)
    assert screen.find(css=".message").text == "One two three"
    assert len(asked.requests) == 2


def test_loses_the_connection_part_way():
    mock_fetch("/api/log")
    mock_fetch("/api/chat", method="POST", pieces=["Half an"], delay=1, cut_off=True)
    mock_fetch("/api/import", method="POST", pieces=[{"done": 1, "total": 3}, {"done": 2, "total": 3}], every=1, cut_off=True)
    screen = render(Chat())
    click(screen.find(text="Ask"))
    wait(1)
    assert screen.find(css=".answer").text == "Half an"
    assert screen.find(role="alert").text == "The connection was lost before the end of the answer"
    click(screen.find(text="Import"))
    assert screen.find(css=".done").text == "1 of 3"
    assert not screen.has(css=".import-error")
    wait(1)
    assert screen.find(css=".done").text == "2 of 3"
    assert screen.has(css=".import-error")


def test_reads_pieces_whole_without_stream():
    mock_fetch("/api/todos", status=503, pieces=["Down ", "for upkeep."], every=1)
    screen = render(RemoteTodos())
    assert screen.has(text="Loading...")
    wait(1)
    assert screen.find(role="alert").text == "Could not load: 503 Service Unavailable: Down for upkeep."
    mock_fetch("/api/todos", pieces=[[{"id": 1, "text": "Milk"}]])
    assert render(RemoteTodos()).find(role="listitem").text == "Milk"
    mock_fetch("/api/log", pieces=[])
    assert render(Chat()).find(css=".log").text == "Done:"


def test_copies_text():
    screen = render(Invite())
    assert screen.copied is None
    click(screen.find(text="Copy link"))
    assert screen.copied == "https://example.com/join"
    assert screen.has(text="Copied!")
    wait(2)
    assert screen.has(text="Copy link")
