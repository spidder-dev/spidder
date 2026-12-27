"""Copy to clipboard.

API keys with a Copy button each. The button says "Copied!" for two
seconds, then goes back; copy again and the two seconds start over. If the
browser won't let the page copy, the key is shown in full, ready to copy by
hand.
"""

from typing import Callable

from spidder import after, component, js, state, div, h1, input, li, p, span, ul
from spidder.ui import Alert, Badge, Button, Icon

# clipboard.js is the few lines of JavaScript that reach the clipboard. In your own app, save it beside
# app.py and write @js("./clipboard.js", ...). This recipe loads the same file from the cookbook's
# repository, so app.py runs on its own.


@js("https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@eafa55e54820e2bc18e3065742016f71bdf5a37d/apps/web/spidder/cookbook/copy-to-clipboard/clipboard.js", name="copyText")
def copy_text(text: str, tag: dict, report: Callable[[dict], None]): ...


KEYS = [
    {
        "id": "live",
        "name": "Production",
        "value": "orb_live_51Hc8RtLq2xZ9wVb3fA0kE7m",
        "tone": "green",
        "badge": "Live",
        "about": "Created Nov 3 by Ada Lovelace · used 2 minutes ago",
    },
    {
        "id": "test",
        "name": "Testing",
        "value": "orb_test_4eC39HqLyjWDarjtT1zdp7dc",
        "tone": "slate",
        "badge": "Test",
        "about": "Created Oct 12 by Grace Hopper · used yesterday",
    },
    {
        "id": "hook",
        "name": "Webhook signing secret",
        "value": "orb_hook_8sJ2kQ0mVb7nX4cP1tL9yR3",
        "tone": "slate",
        "badge": "Webhooks",
        "about": "Checks that events come from us · never shown in logs",
    },
]

# How long "Copied!" stays, in seconds.
COPIED_SECONDS = 2


def masked(value: str) -> str:
    """The key as it is shown: its kind (`orb_live_`) and last four characters, with the rest hidden."""
    kind = value.rsplit("_", 1)[0] + "_"
    return kind + "•" * 12 + value[-4:]


@component
def CopiedFor(seconds: int, on_done: Callable[[], None]):
    """Counts the seconds "Copied!" stays. It is a component of its own so a new copy, with a new key,
    gets a new timer: the old one stops when its component leaves."""
    after(seconds, lambda: on_done())
    return span(className="hidden")


@component
def KeyRow(key_info: dict, copied: bool, refused: bool, on_copy: Callable[[dict], None]):
    return li(
        div(
            span(key_info["name"], className="text-sm font-medium text-zinc-950 dark:text-zinc-50"),
            Badge(key_info["badge"], tone=key_info["tone"]),
            className="flex flex-wrap items-center gap-x-2 gap-y-1",
        ),
        p(key_info["about"], className="mt-0.5 text-xs text-zinc-500 dark:text-zinc-400"),
        div(
            span(masked(key_info["value"]), className="min-w-0 flex-1 truncate font-mono text-[13px] text-zinc-700 dark:text-zinc-300"),
            Button(
                "Copied!" if copied else "Copy",
                on_click=lambda: on_copy(key_info),
                variant="secondary",
                size="sm",
                icon="check" if copied else "copy",
                className="w-[6.5rem] justify-center",
            ),
            className="mt-3 flex items-center gap-2 rounded-lg bg-zinc-50 dark:bg-zinc-800/50 py-1.5 pr-1.5 pl-3 ring-1 ring-zinc-950/[0.06] dark:ring-white/10",
        ),
        div(
            Alert(
                "Your browser didn't let the page copy",
                p("Select the key below and press Ctrl+C, or ⌘C on a Mac."),
                input(
                    value=key_info["value"],
                    readonly=True,
                    aria_label=f"{key_info['name']} key",
                    className="mt-2 w-full rounded-md bg-white dark:bg-zinc-900 px-2.5 py-1.5 font-mono text-[13px] text-zinc-900 dark:text-zinc-100 "
                    "ring-1 ring-zinc-950/10 dark:ring-white/[0.14] focus-visible:outline-2 focus-visible:outline-zinc-900 dark:focus-visible:outline-zinc-100",
                ),
                tone="warning",
            )
            if refused
            else None,
            className="mt-3",
        )
        if refused
        else None,
        className="px-5 py-4 sm:px-6",
    )


@component
def ApiKeys(clipboard: str = "browser"):
    # `clipboard` is "browser" in the app. Tests pass "allow" or "refuse" instead: a browser with no one
    # at it may refuse the real clipboard, or allow it, from one run to the next.
    answer, set_answer = state({"id": "", "n": 0, "ok": False})
    # The copy whose "Copied!" has had its two seconds.
    over, set_over = state(0)

    def copy(key_info: dict):
        tag = {"id": key_info["id"], "n": answer["n"] + 1}
        if clipboard == "browser":
            copy_text(key_info["value"], tag, set_answer)
        else:
            set_answer({**tag, "ok": clipboard == "allow"})

    showing = answer["ok"] and answer["n"] != over
    copied_id = answer["id"] if showing else ""
    refused_id = "" if answer["ok"] else answer["id"]
    names = {k["id"]: k["name"] for k in KEYS}

    return div(
        div(
            span(
                Icon("settings"),
                className="grid size-10 shrink-0 place-items-center rounded-xl bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900",
            ),
            div(
                h1("API keys", className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                p(
                    "Keep these secret: anyone with a key can act as your workspace.",
                    className="mt-0.5 text-sm text-zinc-500 dark:text-zinc-400",
                ),
            ),
            className="flex items-start gap-3 border-b border-zinc-100 dark:border-zinc-800 px-5 py-5 sm:px-6",
        ),
        ul(
            [
                KeyRow(
                    k,
                    copied=copied_id == k["id"],
                    refused=refused_id == k["id"],
                    on_copy=copy,
                    key=k["id"],
                )
                for k in KEYS
            ],
            className="divide-y divide-zinc-100 dark:divide-zinc-800",
        ),
        # Said to screen readers when it changes: the button's new label alone may not be read out.
        p(
            f"Copied the {names[copied_id]} key." if copied_id else "",
            role="status",
            className="sr-only",
        ),
        div(
            [
                CopiedFor(COPIED_SECONDS, on_done=lambda: set_over(n), key=n)
                for n in ([answer["n"]] if showing else [])
            ],
        ),
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white dark:bg-zinc-900 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
    )
