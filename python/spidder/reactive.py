"""The reactive primitives: `@component` and `state`."""

from __future__ import annotations

from typing import TYPE_CHECKING, Any, Callable, Optional, TypeVar

T = TypeVar("T")
F = TypeVar("F", bound=Callable[..., Any])

if TYPE_CHECKING:
    # For editors and type checkers only, which know `typing_extensions`
    # whether or not it is installed. `tests/types` checks these.
    from typing import Literal, ParamSpec, Protocol, TypeAlias, overload

    from typing_extensions import Unpack

    P = ParamSpec("P")
    R_co = TypeVar("R_co", covariant=True)

    class Component(Protocol[P, R_co]):
        """A component, called with its props, and with ``key=`` in a list."""

        __name__: str

        # Its own props, checked.
        @overload
        def __call__(self, *args: P.args, **kwargs: P.kwargs) -> R_co: ...

        # A row of a list also takes `key=`, which is spidder's, not a prop.
        # Python's types can't add a name to `P`, so these props are checked
        # by `spidder check`, not by the editor.
        @overload
        def __call__(self, *args: Any, key: Any, **kwargs: Any) -> R_co: ...

    # What each gives, unpacked into three names, or more for the optional
    # ones: `reload`, or the server's answer and an upload's progress. mypy,
    # the one checker that reads `MYPY` as True, can't unpack a tuple of
    # either length into names, so it gets a tuple of any length.
    MYPY = False
    if not MYPY:
        Fetched: TypeAlias = "tuple[Any, bool, Optional[str], Unpack[tuple[Callable[[], None], ...]]]"
        Sent: TypeAlias = "tuple[Sending, bool, Optional[str], Unpack[tuple[Any, ...]]]"
    else:
        Fetched: TypeAlias = "tuple[Any, ...]"  # type: ignore[no-redef]
        Sent: TypeAlias = "tuple[Any, ...]"  # type: ignore[no-redef]


def component(func: Callable[P, R_co]) -> Component[P, R_co]:
    """Mark a function as a UI component.

    The compiler looks for this decorator to find components. A component is
    *built once*: unlike a React function component, its body runs exactly one
    time, to create real page elements and the *wires* from each live value to
    the node it writes. It never re-runs, which is why an update touches only
    the nodes that actually changed.

    Parameters are props. Type hints are read by the compiler: ``items: list``
    gives ``items`` Python's list semantics, and a parameter named ``on_*`` or
    annotated ``Callable`` is a callback. A parameter named ``children`` holds
    the elements a caller passes in::

        @component
        def Card(title: str, children=None):
            return div(h2(title), children)

    A parameter annotated ``Callable[[...], Element]`` builds elements from
    arguments the component gives it, wherever it calls it; ``None`` from the
    caller's lambda means the component's own::

        @component
        def List(items: list, item: Callable[[str], Element] | None = None):
            return ul([li(item(name) or span(name), key=name) for name in items])
    """
    func.__spidder_component__ = True  # type: ignore[attr-defined]
    return func


def state(initial: T) -> tuple[T, Callable[[T], None]]:
    """Declare a reactive value, returning ``(value, setter)``.

    Must be unpacked into exactly two names::

        count, set_count = state(0)

    ``count`` is a *live value*. Each place the view reads it becomes a *wire*:
    a compiled link to the one text node, class or attribute it writes. Calling
    ``set_count`` writes along those wires and nothing re-runs. The compiler
    finds the wires itself, so there are no dependency lists; run
    ``spidder explain app.py`` to see them.

    At the top of a file it is shared state: one value every component that
    imports it shows and sets, kept while pages change::

        cart, set_cart = state([])   # store.py
    """
    raise _declaration_only("state")


def saved_state(name: str, initial: T) -> tuple[T, Callable[[T], None]]:
    """``state()`` that the browser remembers, on the next visit too::

        name, set_name = saved_state("name", "")

    ``"name"`` is what it is kept under, written out in quotes, and ``""``
    what it is on a first visit. Everything that asks for one name shares one
    value, in the app's other open tabs too. It keeps text, numbers, booleans,
    ``None``, and lists and dicts of them, on this browser and device only:
    not a place for a password, or for the one copy of anything.

    At the top of a file it is shared state that is kept::

        cart, set_cart = saved_state("cart", [])   # store.py
    """
    raise _declaration_only("saved_state")


def _declaration_only(name: str) -> RuntimeError:
    return RuntimeError(
        f"spidder.{name}() is a compile-time declaration and cannot be called at run time. "
        "Run the app with `spidder dev`, or build it with `spidder build`, instead of "
        "running it with Python."
    )


def on_mount(action: Callable[[], Any]) -> None:
    """Run ``action`` once, after the component is on the page::

        on_mount(lambda: set_ready(True))
    """
    raise _declaration_only("on_mount")


def on_cleanup(action: Callable[[], Any]) -> None:
    """Run ``action`` when the component leaves the page: a branch hides it, a
    list removes its row, or the app is unmounted::

        on_cleanup(lambda: on_closed())
    """
    raise _declaration_only("on_cleanup")


def every(seconds: float, action: Callable[[], Any]) -> None:
    """Run ``action`` every ``seconds`` while the component is on the page.

    The timer starts when the component appears and stops by itself when it
    leaves, so it can never outlive it::

        seconds, set_seconds = state(0)
        every(1, lambda: set_seconds(seconds + 1))
    """
    raise _declaration_only("every")


def after(seconds: float, action: Callable[[], Any]) -> None:
    """Run ``action`` once, ``seconds`` after the component appears, unless
    it leaves the page first::

        after(3, lambda: set_toast(None))
    """
    raise _declaration_only("after")


def page_title(text: str) -> None:
    """Name the browser tab while the component is on the page::

        page_title("Reports · Orbit")
        page_title(f"({unread}) Inbox")   # follows unread

    The tab shows the newest title still on the page, so a page a Router
    shows names itself over the layout around it. When the component
    leaves, the title before it comes back.
    """
    raise _declaration_only("page_title")


def theme() -> str:
    """``"light"`` or ``"dark"``, whichever the page shows::

        dark = theme() == "dark"
        Button("☀️ Light" if dark else "🌙 Dark",
               on_click=lambda: set_theme("light" if dark else "dark"))

    What reads it follows it: the button above changes its text when the
    theme changes, by ``set_theme``, by the device under ``"auto"``, or in
    another tab of the app. Read it in a component: a constant at the top of
    a file is worked out once, so ``DARK = theme() == "dark"`` there is an
    error.
    """
    raise _declaration_only("theme")


def theme_choice() -> str:
    """``"light"``, ``"dark"`` or ``"auto"``: what the visitor chose with
    ``set_theme``, kept for this app, else the ``theme`` setting::

        input(type="radio", name="theme", value="auto",
              checked=theme_choice() == "auto", on_change=lambda _: set_theme("auto"))

    ``theme()`` says what the page shows, so after ``set_theme("auto")`` it
    is ``"light"`` or ``"dark"``, as the device is; ``theme_choice()`` stays
    ``"auto"``, over a reload too. What reads it follows it, a choice made
    in another tab included. Read it in a component, as ``theme()``.
    """
    raise _declaration_only("theme_choice")


def set_theme(choice: str) -> None:
    """Show the page ``"light"``, ``"dark"``, or ``"auto"`` (as the device is
    set, following it), in an event handler::

        button("Dark", on_click=lambda: set_theme("dark"))

    The choice is kept in the browser for this app, so the next visit
    starts in it, before the page is drawn. Until a visitor chooses, the
    page shows the ``theme`` setting under ``[tool.spidder]``, light by
    default. Tailwind's ``dark:`` classes apply while the page shows dark.
    """
    raise _declaration_only("set_theme")


def fetch(
    url: Optional[str],
    headers: Optional[dict] = None,
    credentials: Optional[str] = None,
    retries: int = 0,
    stream: Optional[Literal["text", "jsonl"]] = None,
) -> Fetched:
    """Fetch ``url`` and unpack what comes back::

        users, loading, error = fetch("/api/users")
        user, loading, error, reload = fetch(f"/api/users/{user_id}")

    ``data`` is the parsed JSON (or text), ``loading`` is True while a request
    is out, and ``error`` is a message when one fails. An optional fourth name
    is a function that fetches again, for a "Reload" button.

    When the URL reads live values, as in the f-string above, a change in
    them fetches again by itself: there is no dependency list. A slow old
    answer never overwrites a newer one, leaving the page cancels the request,
    and a URL of ``None`` fetches nothing.

    ``headers`` is a dict sent with the request; when it reads state, as a
    sign-in token would, a change fetches again. ``credentials`` is
    ``"omit"``, ``"same-origin"`` or ``"include"`` (send cookies to another
    origin).

    ``retries`` tries again, up to that many more times, when the network
    fails or the server answers 408, 429, 500, 502, 503 or 504: after 0.5
    seconds, then 1, 2..., or as long as a ``Retry-After`` header asks.

    ``stream="text"`` gives the text as it arrives: ``data`` starts as ``""``
    and grows, and ``loading`` is True until the last piece::

        log, running, error = fetch(f"/api/deploys/{deploy_id}/log", stream="text")

    ``stream="jsonl"`` reads JSON Lines, one JSON value on each line:
    ``data`` starts as ``[]``, and gains an item as each line is complete.
    If the connection drops part-way, ``error`` says so and the text so far
    stays. ``retries`` tries again only before the first piece.
    """
    raise _declaration_only("fetch")


_SEND_DOC = """Declare a request that sends data, and unpack what follows it::

        create, creating, error = {name}("/api/todos", then=reload)
        create, creating, error, created = {name}("/api/todos")

    The first name is a function: calling it sends the request, with an
    optional body (a dict or list goes as JSON, a string as text)::

        form(on_submit=lambda: create({{"text": text}}), ...)

    ``creating`` is True while the request is out, and further calls are
    ignored, so a double-clicked Submit sends once. ``error`` holds a message
    when it fails. An optional fourth name holds the server's answer.

    A file picked in ``input(type="file")`` is sent as itself: on its own, as
    its bytes with its type; in a dict, the dict goes as a form
    (``multipart/form-data``), each file a part and each other value its
    ``str()``, a list once per item. An optional fifth name is the upload's
    progress, 0 to 100::

        upload, uploading, error, answer, progress = {name}("/api/photos")
        button("Upload", on_click=lambda: upload({{"photo": files[0], "album": "trip"}}))
        p(f"{{progress}}%")

    ``upload.cancel()`` stops the request still out: ``uploading`` goes back
    to False and progress to 0, with no error, and ``then`` does not run::

        button("Cancel", on_click=upload.cancel, disabled=not uploading)

    ``then`` runs after it succeeds: ``reload`` to refresh a list, a callback
    prop, or a lambda that receives the answer. The URL is read when the
    function is called, so a list row can declare
    ``{name}(f"/api/todos/{{todo['id']}}")``. ``headers``, ``credentials``
    and ``retries`` work as for ``fetch``. Leaving the page cancels a request
    still out.

    ``optimistic`` runs as the request goes, with the body, to show its
    result at once. If the request fails, is cancelled or its component
    leaves the page, each value it set goes back, unless something has
    changed it since::

        like, liking, error = put("/api/like", optimistic=lambda on: set_liked(on))
    """

_STREAM_DOC = """
    ``stream="text"`` gives the answer as it arrives, for one that takes long
    to write, such as an AI's: it starts as ``""`` and grows::

        ask, asking, error, answer = {name}("/api/chat", stream="text")
        p(answer or "Thinking...") if asking else p(answer)
        button("Stop", on_click=ask.cancel)

    ``asking`` is True until the last piece, and ``then`` runs once, with the
    whole text. After ``ask.cancel()``, or a connection that drops part-way,
    the text so far stays.

    ``stream="jsonl"`` reads JSON Lines, one JSON value on each line, such as
    how far a long job is: the answer starts as ``[]``, and gains an item as
    each line is complete::

        start, importing, error, steps = {name}("/api/import", stream="jsonl")
        p(f"{{steps[-1]['done']}} rows done") if steps else None
    """


class Sending:
    """What ``post``, ``put``, ``patch`` and ``delete`` give first: call it
    to send, and ``cancel()`` it to stop."""

    def __call__(self, body: Any = None) -> None:
        """Send the request, with an optional body."""
        raise _declaration_only("a sending function")

    def cancel(self) -> None:
        """Stop the request still out, if there is one: not an error, and
        ``then`` does not run."""
        raise _declaration_only("cancel")


def _sender(name: str):
    def send(
        url: str,
        then: Optional[Callable[..., Any]] = None,
        headers: Optional[dict] = None,
        credentials: Optional[str] = None,
        retries: int = 0,
        optimistic: Optional[Callable[..., Any]] = None,
        stream: Optional[Literal["text", "jsonl"]] = None,
    ) -> Sent:
        raise _declaration_only(name)

    send.__name__ = name
    send.__qualname__ = name
    send.__doc__ = (_SEND_DOC.rstrip() + "\n" + _STREAM_DOC).format(name=name)
    return send


post = _sender("post")
put = _sender("put")
patch = _sender("patch")


def delete(
    url: str,
    then: Optional[Callable[..., Any]] = None,
    headers: Optional[dict] = None,
    credentials: Optional[str] = None,
    retries: int = 0,
    optimistic: Optional[Callable[..., Any]] = None,
) -> Sent:
    raise _declaration_only("delete")


delete.__doc__ = _SEND_DOC.format(name="delete")


def download(
    url: str,
    name: Optional[str] = None,
    then: Optional[Callable[..., Any]] = None,
    headers: Optional[dict] = None,
    credentials: Optional[str] = None,
    retries: int = 0,
) -> Sent:
    """Declare a file to save from the server, and unpack what follows it::

        save, saving, error = download("/api/sales.csv")
        button("Download", on_click=save, disabled=saving)

    The first name is a function: calling it asks for the file and saves it.
    ``saving`` is True meanwhile, further calls are ignored, and
    ``save.cancel()`` stops it. When the server answers with an error,
    nothing is saved, and ``error`` says why.

    The file is called ``name``, or what the server's ``Content-Disposition``
    calls it, or the end of the URL. An optional fourth name holds what it
    was, and ``then`` receives it.

    A plain link, ``a("Download", href="/sales.csv", download=True)``, is
    enough for a file anyone may have. This one sends ``headers``, such as a
    sign-in token's, which a link can't, and ``credentials`` and ``retries``
    as ``fetch`` does. The file is held in memory until it is saved.
    """
    raise _declaration_only("download")


def clipboard() -> tuple[Callable[[Any], None], bool, Optional[str]]:
    """Copy text for the user to paste elsewhere::

        copy, copied, error = clipboard()
        button("Copied!" if copied else "Copy", on_click=lambda: copy("pip install spidder"))

    The first name is a function: call it with the text, in an event handler.
    ``copied`` is True for two seconds after it worked, then False again;
    copying once more starts the two seconds over. ``error`` is a message
    when the browser refused, as it may when the click was long ago, and on
    a page that is not ``https://`` or on this machine. Show the text then,
    for the user to copy by hand.

    Each ``clipboard()`` has a ``copied`` of its own: in a list, give each row
    its own by making the row a component.
    """
    raise _declaration_only("clipboard")


def preview(file: Optional[dict]) -> Optional[str]:
    """An address the page can show a picked file from, before it is sent::

        files, set_files = state([])
        input(type="file", accept="image/*", on_change=lambda picked: set_files(picked))
        img(src=preview(files[0]) if files else "", alt="The picked photo")

    A file input's ``on_change`` receives a list of the picked files, each a
    dict of ``name``, ``size`` (bytes) and ``type``; so does any element's
    ``on_drop``, with the files dropped on it::

        div("Drop photos here", on_drop=lambda dropped: set_files(dropped))
 ``preview`` gives an
    address for one; the address is freed when the file shown changes and
    when the component leaves the page. ``preview(None)`` is ``None``.
    """
    raise _declaration_only("preview")


def read_text(file: Optional[dict], encoding: str = "utf-8") -> tuple[Optional[str], bool, Optional[str]]:
    """Read a picked file's contents, in a component's body::

        files, set_files = state([])
        text, reading, error = read_text(files[0] if files else None)
        input(type="file", accept=".csv", on_change=lambda picked: set_files(picked))

    It works as ``fetch`` does: picking another file reads that one.
    ``text`` is ``None`` while the file is read, for ``None``, and when the
    file cannot be read; ``error`` then says why. The bytes are decoded as
    Python decodes them, with ``encoding``: ``"utf-8-sig"`` drops the
    byte-order mark spreadsheet programs write, which ``"utf-8"`` keeps.
    The file is read in the browser and sent nowhere.
    """
    raise _declaration_only("read_text")


def merge_classes(ours: str, yours: str = "") -> str:
    """A component's own Tailwind classes with the caller's on top.

    In the compiled app, a class of yours that sets what one of ours sets
    (the same property, under the same variants such as `hover:`) replaces
    it, so `merge_classes("px-3 bg-zinc-900", "bg-blue-600")` gives
    `"px-3 bg-blue-600"`. Made for a `className` parameter::

        @component
        def Panel(children=None, className: str = ""):
            return div(children, className=merge_classes("rounded-xl p-6", className))
    """
    return f"{ours} {yours}".strip()


def Router(
    routes: dict,
    not_found: Optional[Callable[..., Any]] = None,
    error: Optional[Callable[..., Any]] = None,
) -> Any:
    """Show the page for the URL's path, from a table of paths and pages::

        @component
        def App():
            return div(
                nav(a("Home", href="/"), a("Users", href="/users")),
                Router(
                    {"/": Home, "/users": Users, "/users/<id>": User},
                    not_found=NotFound,
                ),
            )

        @component
        def User(id: str):
            return h1(f"User {id}")

    A ``<param>`` matches any one part of the path, and the page receives it
    as the prop of the same name, as a string. Where several paths match,
    fixed text wins over a param, so ``/users/new`` can have its own page.
    The compiler checks the table: each page is a component, and each param
    is one of its props.

    Links to the app's own pages, ``a("Users", href="/users")``, change the
    page without reloading it; so does ``navigate()``. Moving between paths
    of the same page (``/users/1`` to ``/users/2``) keeps the page and
    updates only what reads the param.

    A page that raises an error, while it is built or later (``int(id)`` at
    ``/users/abc``, say), is taken away, and ``error=`` is shown in its
    place. It may take the error as ``message: str``, such as ``"ValueError:
    invalid literal for int() with base 10: 'abc'"``::

        @component
        def Oops(message: str):
            return p(f"Something went wrong: {message}")

    Without ``error=``, nothing is shown in the page's place. The next change
    of path builds its page afresh. An error in an event handler is not the
    page's: the page stays.
    """
    raise _declaration_only("Router")


def navigate(to: str, replace: bool = False, scroll: bool = True) -> None:
    """Go to another page of the app, in an event handler::

        button("Open", on_click=lambda: navigate(f"/users/{id}"))

    The address bar changes and the back button returns, as with a link.
    With ``replace=True`` the visit takes the place of the current one, as
    for a search box that updates the query while typing::

        input(value=query.get("q", ""),
              on_input=lambda text: navigate("?" + urlencode({"q": text}), replace=True))

    (``urlencode`` from ``urllib.parse`` keeps an ``&`` or ``#`` that was
    typed as part of the text.)

    A new address starts at the top of the page. With ``scroll=False`` the
    page stays where it is, as when a list halfway down it turns to its next
    page: ``navigate("?page=2", scroll=False)``. Going back returns to where
    the page was, as after any other visit.

    A path starting with ``/`` is within the app's folder (see ``--base``).
    """
    raise _declaration_only("navigate")


def unique_id(prefix: str = "") -> str:
    """An id no other element on the page has, made once for each copy of
    the component, in its body::

        field = unique_id("field")      # "field-sp1", then "field-sp2"
        return label(
            input(id=field, aria_describedby=f"{field}-error"),
            span(error, id=f"{field}-error"),
        )

    Use it to tie elements together for screen readers (an error to its
    field, a tab to its panel) and to say where ``focus()`` goes.
    """
    raise _declaration_only("unique_id")


def focus(id: str) -> None:
    """Move the keyboard focus to the element with ``id``, in an event
    handler, once the page shows what the handler changed::

        on_keydown=lambda key: (set_selected(i + 1), focus(f"{tabs}-{i + 1}"))
        if key == "ArrowRight" else None

    No element has the id: nothing happens.
    """
    raise _declaration_only("focus")


def location() -> tuple[str, dict]:
    """The URL, as two live values: the path within the app and the query
    string, as a dict of its first values::

        path, query = location()
        a("Search", href="/search", className="font-bold" if path == "/search" else "")
        p(f"Results for {query.get('q', '')}")

    Both update when the URL changes, by a link, ``navigate()`` or the back
    button, and only what reads them is written.
    """
    raise _declaration_only("location")


def js(module: str, *, name: str | None = None) -> Callable[[F], F]:
    """Declare a JavaScript function, for what spidder cannot do itself::

        @js("./chart.js")
        def draw_chart(element, points: list): ...

    ``module`` is a JavaScript file beside this one (``"./chart.js"``),
    copied into the build with the app's files it imports, or a URL
    (``"https://cdn.jsdelivr.net/npm/canvas-confetti@1.9.3/+esm"``).
    ``name`` is the function's name there when it differs, or
    ``"default"`` for a default export. The body stays ``...``: calls are
    checked against these parameters, and the JavaScript runs.

    Call it in a view, a handler, ``on_mount`` or a helper. Its result is a
    value only when it says what it returns (``-> str``): JavaScript may
    return what Python can't read, such as a Promise. To draw into an
    element, give it the element with ``use=``::

        div(className="h-64", use=lambda el: draw_chart(el, points))

    which runs once the element is on the page, again when ``points``
    changes, and calls a function it returns before each run and when the
    element leaves. A setter can be passed in, so JavaScript can set state:
    ``locate(set_place)``. A parameter annotated ``Callable`` takes a handler
    too, a lambda or a ``def`` of the component's, as an event does::

        @js("./clicks.js", name="watchClicks")
        def watch_clicks(element, report: Callable[[int], None]): ...

        div(use=lambda el: watch_clicks(el, lambda n: set_clicks(clicks + n)))
    """

    def declare(function: F) -> F:
        return function

    return declare
