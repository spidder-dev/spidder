"""Components for the tests of `spidder.testing` (test_*.py beside this)."""

from typing import Callable

from spidder import clipboard, component, saved_state, state, after, every, div, span, button, input, label, ul, li, h1, select, option, form, p
from spidder import a, fetch, location, nav, navigate, page_title, post, read_text, Router, set_theme, theme, theme_choice
from spidder import audio, img, video
from looks import theme_word
from spidder.ui import BarChart, DataChart, DataTable, Switch, ThemeToggle, VirtualList

# Shared state: each test must start with it fresh.
visits, set_visits = state(0)


@component
def Counter(start: int = 0):
    count, set_count = state(start)
    return div(
        span(f"{count}", role="status"),
        button("+", on_click=lambda: set_count(count + 1)),
        button("-", on_click=lambda: set_count(count - 1), disabled=count <= 0),
    )


@component
def Visits():
    return button(f"Visits: {visits}", on_click=lambda: set_visits(visits + 1))


@component
def Todos(start: list = []):
    todos, set_todos = state(start)
    text, set_text = state("")
    return div(
        h1("Todos"),
        form(
            label("New todo", for_="new"),
            input(id="new", value=text, on_input=set_text),
            button("Add", type="submit"),
            on_submit=lambda: (set_todos(todos + [text]), set_text("")) if text else None,
        ),
        ul([li(todo, button("×", aria_label=f"Remove {todo}", on_click=lambda: set_todos([t for t in todos if t != todo])), key=todo) for todo in todos]),
        p(f"{len(todos)} left", class_name="left"),
    )


@component
def Settings():
    size, set_size = state("m")
    news, set_news = state(False)
    return div(
        label("Size", select(option("Small", value="s"), option("Medium", value="m"), option("Large", value="l"), option("Huge", value="xl", hidden=True), value=size, on_change=set_size)),
        label(input(type="checkbox", checked=news, on_change=set_news), "Send news"),
        p(f"size={size} news={news}", class_name="summary"),
        span("Help", title="help", class_name="help small"),
    )


@component
def Later():
    shown, set_shown = state(False)
    after(0.1, lambda: set_shown(True))
    return div(p("Saved") if shown else p("Saving..."))


@component
def Broken():
    count, set_count = state(1)
    return button(f"{10 // count}", on_click=lambda: set_count(count - 1))


@component
def RemoteTodos():
    # From a server: tests stand in for it with mock_fetch().
    todos, loading, error, reload = fetch("/api/todos")
    text, set_text = state("")
    add, adding, add_error = post("/api/todos", then=lambda saved: (set_text(""), reload()))
    return div(
        p("Loading...") if loading else p(f"{len(todos)} todos" if todos else "No todos", class_name="count"),
        p(f"Could not load: {error}", role="alert") if error else p(""),
        ul([li(todo["text"], key=todo["id"]) for todo in todos] if todos else []),
        form(
            input(value=text, on_input=set_text, aria_label="New todo"),
            button("Add", type="submit", disabled=adding),
            on_submit=lambda: add({"text": text, "done": False}),
        ),
        p(f"Could not add: {add_error}", class_name="add-error") if add_error else p(""),
    )


@component
def Home():
    return div(h1("Home"), a("Ada", href="/users/ada"))


@component
def User(id: str):
    path, query = location()
    page_title(f"User {id}")
    return div(h1(f"User {id}"), p(f"tab {query.get('tab', 'about')}"), button("Back home", on_click=lambda: navigate("/")))


@component
def Missing():
    return h1("No such page")


@component
def Pages():
    return div(nav(a("Home", href="/")), Router({"/": Home, "/users/<id>": User}, not_found=Missing))


@component
def Photos():
    files, set_files = state([])
    upload, uploading, error, answer, progress = post("/api/photos")
    return div(
        label("Photos", input(type="file", multiple=True, on_change=set_files)),
        ul([li(f"{f['name']} {f['type']}", key=f["name"]) for f in files]),
        button("Upload", disabled=not files, on_click=lambda: upload({"album": "trip", "photo": files[0]})),
        p(f"{progress}% {answer['saved'] if answer else ''}", class_name="progress"),
    )


@component
def Import():
    # What is in a picked file, read here in the browser.
    file, set_file = state(None)
    text, reading, problem = read_text(file)
    return div(
        label("Notes", input(type="file", on_change=lambda files: set_file(files[0]))),
        p(problem or ("Reading" if reading else text or "Nothing"), className="text"),
    )


@component
def Search():
    # A placeholder and no label: find(label=) says why it finds nothing.
    return div(input(placeholder="Search"), button("Go"))


@component
def NameForm(on_save: Callable[[str], None], on_cancel: Callable[[], None]):
    # Tells its parent what happened: a test gives it calls() to see what.
    name, set_name = state("")
    return form(
        label("Name", for_="name"),
        input(id="name", value=name, on_input=set_name),
        button("Save", type="submit"),
        button("Cancel", type="button", on_click=on_cancel),
        on_submit=lambda: on_save(name),
    )


@component
def Toast():
    shown, set_shown = state(True)
    after(3, lambda: set_shown(False))
    return div(p("Saved", role="status") if shown else None)


@component
def Ticker():
    ticks, set_ticks = state(0)
    every(1, lambda: set_ticks(ticks + 1))
    return span(f"{ticks}", role="timer")


def clock(seconds: float) -> str:
    whole = int(seconds)
    return f"{whole // 60}:{whole % 60:02d}"


@component
def Player(src: str):
    # What a video does by itself, a test says with fire().
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    length, set_length = state(None)
    level, set_level = state(1.0)
    finished, set_finished = state(False)
    problem, set_problem = state("")

    def started():
        set_playing(True)
        set_finished(False)

    return div(
        video(
            src=src,
            aria_label="Talk",
            on_play=started,
            on_pause=lambda: set_playing(False),
            on_ended=lambda: set_finished(True),
            on_timeupdate=set_at,
            on_loadedmetadata=set_length,
            on_volumechange=set_level,
            on_error=set_problem,
        ),
        p("Playing" if playing else "Paused", role="status"),
        p(f"{clock(at)} / {'?:??' if length is None else clock(length)}", className="time"),
        p(f"Volume {round(level * 100)}%", className="volume"),
        p("Finished") if finished else None,
        p(problem, role="alert") if problem else None,
    )


@component
def Photo(src: str):
    size, set_size = state(None)
    broken, set_broken = state(False)
    return div(
        img(src=src, alt="A photo", on_load=set_size, on_error=lambda: set_broken(True)),
        p("Loading" if size is None else f"{size['width']} by {size['height']}", className="size"),
        p("Couldn't load the photo", role="alert") if broken else None,
    )


@component
def Remote():
    # The app plays, pauses and seeks with paused= and current_time=; in a
    # test the video's stand-in answers with the events a browser sends.
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    heard, set_heard = state("")
    return div(
        video(
            src="/talk.mp4",
            paused=not playing,
            current_time=at,
            on_play=lambda: set_heard(heard + "play "),
            on_pause=lambda: set_heard(heard + "pause "),
            on_seeked=lambda: set_heard(heard + "seeked "),
        ),
        button("Pause" if playing else "Play", on_click=lambda: set_playing(not playing)),
        button("Skip", on_click=lambda: set_at(at + 10)),
        p(heard, className="heard"),
    )


@component
def Jukebox():
    # An audio with no controls is never seen: the app's own button plays it.
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    return div(
        audio(
            src="/song.mp3",
            paused=not playing,
            on_play=lambda: set_playing(True),
            on_pause=lambda: set_playing(False),
            on_timeupdate=set_at,
        ),
        button("Pause" if playing else "Play", on_click=lambda: set_playing(not playing)),
        p(f"{at:.0f} s", className="at"),
    )


@component
def ClassScroller():
    # The same box, its overflow set by a class only: a test's page has no
    # Tailwind, so it shows all 1,000 px and doesn't scroll.
    return div(div(style="height: 1000px"), className="tall overflow-y-auto", style="height: 100px")


@component
def LongList():
    # 1,000 rows of 40 px in 200 px: spidder.ui's VirtualList builds only
    # those in view, and scrolls in a test's page, which has no Tailwind.
    return VirtualList([f"Row {n}" for n in range(1000)], row_height=40, height=200, label="Rows")


@component
def Scroller():
    # A box 100 px tall holding 1,000 px: on_scroll says how far down it is,
    # and how many times it was heard.
    down, set_down = state(0.0)
    heard, set_heard = state(0)

    def moved(top: float):
        set_down(top)
        set_heard(heard + 1)

    return div(
        div(div(style="height: 1000px"), className="box", style="height: 100px; overflow-y: auto", on_scroll=moved),
        p(f"{down:.0f} down", className="down"),
        p(f"heard {heard}", className="heard"),
    )


@component
def Revenue():
    # spidder.ui's charts are drawn in Python; a test reads them through the
    # arrow keys and the table, as a screen reader does.
    months = [{"month": m, "revenue": r} for m, r in [("Oct", 12400), ("Nov", 15100), ("Dec", 9800)]]
    return BarChart(months, x="month", y="revenue", label="Revenue", prefix="$")


@component
def Themed():
    # theme() says what the page shows; render(theme=) picks it in a test.
    dark = theme() == "dark"
    return div(
        p(f"Showing {theme()}", className="shown"),
        p(f"Chose {theme_choice()}", className="chose"),
        button("Light" if dark else "Dark", on_click=lambda: set_theme("light" if dark else "dark")),
        button("Device", on_click=lambda: set_theme("auto")),
    )


def theme_line() -> str:
    # Reads theme() only through a helper of another file.
    return "It is " + theme_word()


def is_dark() -> bool:
    return theme() == "dark"


@component
def ThemedByHelpers():
    # Helpers at the top of a file that read theme(): what they return follows it.
    return div(
        p(theme_word(), className="word"),
        p(theme_line(), className="line"),
        p(f"dark={'on' if is_dark() else 'off'}", className="dark"),
        button("Dark", on_click=lambda: set_theme("dark")),
        button("Light", on_click=lambda: set_theme("light")),
    )


@component
def ThemeSwitch():
    # spidder.ui's ThemeToggle: a moon on a light page, a sun on a dark one,
    # heard as a toggle button that says whether dark is on.
    return div(ThemeToggle(), p(f"Showing {theme()}", className="shown"))


@component
def Alerts():
    # spidder.ui's Switch: a button with role "switch", ticked by aria-checked.
    on, set_on = state(False)
    return div(Switch(label="Alerts", checked=on, on_change=set_on), p(f"alerts={on}", className="alerts"))


def dollars(amount):
    return f"${amount:,.2f}"


@component
def Cell(column: dict, value: float):
    return p(column["format"](value) if column.get("format") else str(value), className="cell")


@component
def Formats():
    # Functions kept in dicts: a helper by its name, and a lambda that reads
    # the component's state, called in a row and in a child component.
    unit, set_unit = state("%")
    columns = [{"key": "sales", "format": dollars}, {"key": "share", "format": lambda value: f"{value}{unit}"}, {"key": "count"}]
    return div(
        ul([li(column["format"](5), key=column["key"], className="row") for column in columns if column.get("format")]),
        div([Cell(column, 1200) for column in columns]),
        button("Points", on_click=lambda: set_unit(" pts")),
    )


@component
def Orders():
    # spidder.ui's DataTable: its rows stay on the server, which it asks for
    # one page at a time.
    return DataTable("/api/orders", label="Orders", page_size=2, download=True, columns=[{"key": "total", "format": dollars}])


@component
def OpenOrders():
    # The same, with filters above the rows. The totals need nothing here.
    return DataTable(
        "/api/orders",
        label="Orders",
        page_size=2,
        columns=[{"key": "status", "filter": ["Open", None]}, {"key": "total", "format": dollars, "filter": True}],
    )


@component
def HiddenOrders():
    # A button that hides columns, and one that starts hidden.
    return DataTable("/api/orders", page_size=2, link=True, search=True, hide_columns=True, columns=[{"key": "email", "hidden": True}])


@component
def ChartedOrders():
    # A bar that is pressed shows its rows in the table.
    return div(
        DataChart("/api/orders", x="status", y="total", label="By status", horizontal=True),
        DataTable("/api/orders", page_size=2, link=True, search=True, columns=[{"key": "status", "filter": ["Open", "Paid"]}]),
    )


@component
def PickedOrders():
    # Rows to tick, a button that sends them, and one that asks first.
    return DataTable("/api/orders", page_size=2, pick="order", actions={"Mark as paid": "/api/orders/paid", "Delete": {"url": "/api/orders/delete", "confirm": "Delete these orders?"}})


@component
def LinkedOrders():
    # The same, with what is showing kept in the page's link.
    return DataTable("/api/orders", label="Orders", page_size=2, link=True, columns=[{"key": "status", "filter": ["Open", None]}, {"key": "total", "filter": True}])


@component
def Customers():
    # A small chart in each row: a list of numbers, and one out of 100.
    return DataTable(
        "/api/customers",
        page_size=2,
        columns=[{"key": "sales", "chart": "line", "format": dollars}, {"key": "stock", "chart": "progress"}],
    )


@component
def Draft():
    # Remembered by the browser; in a test, by the test's page.
    text, set_text = saved_state("draft", "")
    return div(input(value=text, on_input=set_text, aria_label="Draft"), p(text or "nothing kept"))


@component
def Invite():
    copy, copied, error = clipboard()
    return div(button("Copied!" if copied else "Copy link", on_click=lambda: copy("https://example.com/join")), p(error))


@component
def Chat():
    messages, set_messages = state([])
    ask, asking, error, answer = post("/api/chat", stream="text", then=lambda whole: set_messages(messages + [whole]))
    log, running, log_error = fetch("/api/log", stream="text")
    start, importing, import_error, steps = post("/api/import", stream="jsonl")
    return div(
        [p(message, key=i, className="message") for i, message in enumerate(messages)],
        p("Thinking...", role="status") if asking else None,
        p(error, role="alert") if error else None,
        button("Ask", on_click=lambda: ask({"question": "Why?"})),
        button("Stop", on_click=ask.cancel),
        p(answer, className="answer"),
        p(f"{'Running' if running else 'Done'}: {log}", className="log"),
        button("Import", on_click=lambda: start()),
        p(f"{steps[-1]['done']} of {steps[-1]['total']}", className="done") if steps else None,
        p(import_error, className="import-error") if import_error else None,
    )
