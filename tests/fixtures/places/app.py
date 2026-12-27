# For tests/places.mjs and crates/spidder-compiler/tests/inspect.rs: an app
# with every way an element comes to be on the page. A comment `# @name` marks
# the line of the element whose id is `name`; é in this one moves every byte
# after it along.
from parts.row import Row
from parts.store import cart, set_cart
from spidder import (
    Router,
    after,
    button,
    component,
    div,
    every,
    fetch,
    h1,
    input,
    location,
    navigate,
    p,
    post,
    set_theme,
    span,
    state,
    theme,
    ul,
)
from spidder.ui import Button, Card


@component
def Home():
    return p("Home", id="home")  # @home


@component
def Item(id: str):
    return p(f"Item {id}", id="item")  # @item


@component
def Panel(*children, title: str):
    return div(  # @panel
        h1(title, id="panel-title"),  # @panel-title
        children,
        id="panel",
    )


@component
def App():
    count, set_count = state(1)
    price = 20
    total = count * price
    todos, set_todos = state([{"id": 1, "text": "one"}])
    text, set_text = state("")
    open, set_open = state(False)
    seconds, set_seconds = state(0)
    path, query = location()
    orders, loading, error, reload = fetch(f"/api/orders?n={count}")
    save, saving, failed = post("/api/orders", then=lambda order: set_todos(todos + [order]))

    every(60, lambda: set_seconds(seconds + 1))
    after(60, lambda: set_open(False))

    def add():
        set_todos(todos + [{"id": len(todos) + 1, "text": text}])
        set_text("")

    def reset():
        add()
        set_count(0)

    return div(  # @app-root
        h1("Fixed", id="fixed"),  # @fixed
        p(f"Costs {price}", id="price"),  # @price
        p(f"Total: {total}", id="total", className="on" if open else "off"),  # @total
        button("More", id="more", on_click=lambda: set_count(count + 1)),  # @more
        button("Reset", id="reset", on_click=reset),  # @reset
        input(id="typed", value=text, on_input=set_text),  # @typed
        button("Add", id="add", on_click=add),  # @add
        ul(  # @list
            [Row(todo, on_delete=lambda id: set_todos([t for t in todos if t["id"] != id]), key=todo["id"]) for todo in todos],
            id="list",
        ),
        button("Open", id="open", on_click=lambda: set_open(not open)),  # @open
        div(  # @branch
            span("Inside", id="inside") if open else None,  # @inside
            id="branch",
        ),
        Panel(  # @call-panel
            p("From the caller", id="child"),  # @child
            title=f"Panel {count}",
        ),
        Button("Buy", id="buy", disabled=count == 0, on_click=lambda: set_cart(cart + [count])),  # @buy
        Button("Send", id="send", disabled=text == "" or count == 0),  # @send
        Card(  # @card
            "Cart",
            p(f"{len(cart)} in the cart", id="in-card"),  # @in-card
        ),
        p("Loading" if loading else f"{len(orders or [])} orders", id="orders"),  # @orders
        button("Again", id="again", on_click=reload),  # @again
        button("Save", id="save", disabled=saving, on_click=lambda: save({"n": count})),  # @save
        button("Item 2", id="go", on_click=lambda: navigate("/items/2")),  # @go
        button("Dark", id="dark", on_click=lambda: set_theme("dark")),  # @dark
        p(f"{theme()} {path} {seconds}", id="around"),  # @around
        Router({"/": Home, "/items/<id>": Item}),  # @router
        id="app-root",
    )
