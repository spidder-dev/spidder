from typing import Callable

from spidder import component, state, fetch, post, patch, delete, div, form, input, button, ul, li, span, p


@component
def TodoRow(todo: dict, on_changed: Callable[[], None]):
    # Each row sends to its own URL: the URL is read when the function is called.
    toggle, toggling, toggle_error = patch(f"/learn-api/todos/{todo['id']}", then=on_changed)
    remove, removing, remove_error = delete(f"/learn-api/todos/{todo['id']}", then=on_changed)

    return li(
        className="flex items-center gap-3 py-2",
        children=[
            button(
                "✓" if todo["done"] else "",
                aria_label="Mark as not done" if todo["done"] else "Mark as done",
                disabled=toggling,
                on_click=lambda: toggle({"done": not todo["done"]}),
                className="flex size-5 items-center justify-center rounded border text-xs disabled:opacity-40 "
                + ("border-red-500 bg-red-600 text-white" if todo["done"] else "border-white/25 text-transparent"),
            ),
            span(todo["text"], className="flex-1 " + ("text-zinc-500 line-through" if todo["done"] else "")),
            span(toggle_error or remove_error, className="text-xs text-red-400") if toggle_error or remove_error else None,
            button("Deleting…" if removing else "Delete", disabled=removing, on_click=remove, className="text-xs text-zinc-400 hover:text-white disabled:opacity-40"),
        ],
    )


@component
def Todos():
    todos, loading, error, reload = fetch("/learn-api/todos")
    text, set_text = state("")
    create, creating, create_error = post("/learn-api/todos", then=lambda created: (set_text(""), reload()))

    return div(
        className="flex w-[26rem] max-w-full flex-col gap-4",
        children=[
            form(
                on_submit=lambda: create({"text": text.strip()}),
                className="flex gap-2",
                children=[
                    input(
                        value=text,
                        placeholder="Something to do",
                        on_input=lambda t: set_text(t),
                        className="flex-1 rounded-lg border border-white/15 bg-zinc-900 px-3 py-2 text-white placeholder:text-zinc-500",
                    ),
                    button(
                        "Adding…" if creating else "Add",
                        type="submit",
                        disabled=creating or text.strip() == "",
                        className="rounded-lg bg-red-600 px-3 py-2 text-sm text-white disabled:cursor-not-allowed disabled:opacity-40",
                    ),
                ],
            ),
            p(f"Could not add: {create_error}", className="text-sm text-red-400") if create_error else None,
            p(f"Could not load: {error}", className="text-sm text-red-400") if error else None,
            ul(
                className="divide-y divide-white/10",
                children=[TodoRow(todo, key=todo["id"], on_changed=reload) for todo in todos],
            )
            if todos
            else p("Loading…" if loading else "Nothing to do.", className="text-sm text-zinc-400"),
        ],
    )
