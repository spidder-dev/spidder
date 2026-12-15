"""Components for the tests of `spidder.testing` (test_*.py beside this)."""

from spidder import component, state, after, div, span, button, input, label, ul, li, h1, select, option, form, p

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
        label("Size", select(option("Small", value="s"), option("Medium", value="m"), option("Large", value="l"), value=size, on_change=set_size)),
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
