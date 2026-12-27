"""Login gate.

An invoicing app with public pages and private ones. Open a private page
while signed out and you are sent to the sign-in page, with the address you
wanted kept in the link; sign in and you land back there, not on a default
page. Sign out and the private pages close again.
"""

from urllib.parse import urlencode

from spidder import Router, a, button, component, div, focus, form, h1, h2, header, li, location, main, nav, navigate, on_mount, p, span, state, ul
from spidder.ui import Alert, Avatar, Badge, Button, Icon, TextField

PANEL = "rounded-2xl bg-white p-6 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] sm:p-8"
PLAIN = "bg-none bg-zinc-100 text-zinc-700 shadow-none"

# Who is signed in, for the whole app: None, or their account. State made at the top of a file is shared by
# every component that reads it, so the header, the pages and the sign-in form all see the same one.
account, set_account = state(None)

# The one account this demo knows. A real app asks its server, as the login form recipe does.
DEMO = {"email": "ada@ledger.app", "password": "ledger", "name": "Ada Lovelace"}

INVOICES = [
    {"id": "INV-1042", "client": "Analytical Engines Ltd", "amount": 4200.0, "due": "Jan 6", "status": "Overdue"},
    {"id": "INV-1043", "client": "Difference & Co", "amount": 1850.0, "due": "Jan 12", "status": "Sent"},
    {"id": "INV-1044", "client": "Jacquard Looms", "amount": 960.0, "due": "Jan 19", "status": "Draft"},
    {"id": "INV-1039", "client": "Babbage Brothers", "amount": 3100.0, "due": "Dec 20", "status": "Paid"},
    {"id": "INV-1036", "client": "Somerville Press", "amount": 720.0, "due": "Dec 9", "status": "Paid"},
]
TONES = {"Overdue": "red", "Sent": "blue", "Draft": "slate", "Paid": "green"}

# The links in the header. Invoices and Settings are private: they need an account.
MENU = [("Home", "/"), ("Pricing", "/pricing"), ("Invoices", "/invoices"), ("Settings", "/settings")]


def money(amount: float) -> str:
    return f"${amount:,.2f}"


def safe_next(target: str) -> str:
    """Where to go after signing in: the page asked for, if it is one of this app's own."""
    # Only a path on this site: "//evil.example" or "https://..." in a link someone sent you would
    # otherwise take you off it, signed in and trusting.
    if target.startswith("/") and not target.startswith("//") and not target.startswith("/login"):
        return target
    return "/invoices"


@component
def SignInFirst():
    """Shown in place of a private page while nobody is signed in: it sends you to sign in, and back here after."""
    path, query = location()
    here = path + ("?" + urlencode(query) if query else "")
    # replace=True: the private address doesn't stay in the history, so Back from the sign-in page
    # doesn't bounce you straight back to it.
    on_mount(lambda: navigate("/login?" + urlencode({"next": here}), replace=True))
    return p("Taking you to sign in…", role="status", className="py-16 text-center text-sm text-zinc-500")


@component
def Heading(text: str, sub: str):
    return div(
        className="mb-6",
        children=[
            h1(text, className="text-2xl font-semibold tracking-tight text-zinc-950"),
            p(sub, className="mt-1 text-sm text-zinc-500"),
        ],
    )


@component
def Home():
    return div(
        className="mx-auto max-w-2xl py-10 text-center sm:py-14",
        children=[
            Badge("New: reminders that send themselves", tone="slate", className="mb-5"),
            h1("Send invoices. Get paid on time.", className="text-3xl font-semibold tracking-tight text-zinc-950 sm:text-4xl"),
            p(
                "Ledger keeps every invoice, client and payment in one place, and nudges the people who owe you.",
                className="mx-auto mt-3 max-w-md text-zinc-500",
            ),
            div(
                className="mt-7 flex flex-wrap justify-center gap-3",
                children=[
                    a("Open your invoices", href="/invoices",
                      className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-800"),
                    a("See pricing", href="/pricing",
                      className="rounded-lg px-4 py-2 text-sm font-medium text-zinc-700 ring-1 ring-zinc-200 hover:bg-zinc-50"),
                ],
            ),
        ],
    )


@component
def Plan(name: str, price: str, points: list, best: bool):
    return div(
        className="flex flex-col rounded-xl border bg-white p-5 shadow-xs "
        + ("border-zinc-900" if best else "border-zinc-200"),
        children=[
            div(
                className="flex items-center justify-between",
                children=[p(name, className="text-sm font-medium text-zinc-950"), Badge("Popular", tone="slate") if best else None],
            ),
            p(children=[span(price, className="text-3xl font-semibold tracking-tight text-zinc-950"), span(" / month", className="text-sm text-zinc-500")],
              className="mt-2"),
            ul(
                className="mt-4 flex flex-col gap-2 text-sm text-zinc-600",
                children=[
                    li(className="flex items-center gap-2", children=[Icon("check", size="sm", className="text-zinc-900"), span(point)], key=point)
                    for point in points
                ],
            ),
        ],
    )


@component
def Pricing():
    return div(
        className="mx-auto max-w-2xl",
        children=[
            Heading("Pricing", "Free while you're small. Public, like this page: no account needed."),
            div(
                className="grid gap-4 sm:grid-cols-2",
                children=[
                    Plan("Starter", "$0", ["10 invoices a month", "Card and bank payments", "Email reminders"], False),
                    Plan("Business", "$19", ["Unlimited invoices", "Your logo and colours", "Reminders that send themselves"], True),
                ],
            ),
        ],
    )


@component
def InvoiceList():
    owed = sum(invoice["amount"] for invoice in INVOICES if invoice["status"] in ("Sent", "Overdue"))
    return div(
        children=[
            Heading("Invoices", f"{money(owed)} outstanding across {len(INVOICES)} invoices."),
            ul(
                className="divide-y divide-zinc-100 rounded-xl border border-zinc-200 bg-white shadow-xs",
                children=[
                    li(
                        a(
                            href=f"/invoices/{invoice['id']}",
                            className="flex items-center gap-4 px-4 py-3 hover:bg-zinc-50",
                            children=[
                                div(
                                    className="min-w-0 flex-1",
                                    children=[
                                        p(invoice["client"], className="truncate text-sm font-medium text-zinc-900"),
                                        p(f"{invoice['id']} · Due {invoice['due']}", className="text-xs text-zinc-500"),
                                    ],
                                ),
                                div(
                                    className="flex shrink-0 flex-col items-end gap-1 sm:flex-row-reverse sm:items-center sm:gap-4",
                                    children=[
                                        span(money(invoice["amount"]), className="text-right text-sm tabular-nums text-zinc-900 sm:w-24"),
                                        Badge(invoice["status"], tone=TONES[invoice["status"]]),
                                    ],
                                ),
                            ],
                        ),
                        key=invoice["id"],
                    )
                    for invoice in INVOICES
                ],
            ),
        ]
    )


@component
def Invoices():
    # Every private page starts the same way: itself if someone is signed in, the way to sign in if not.
    return InvoiceList() if account else SignInFirst()


@component
def InvoiceDetail(invoice: dict):
    return div(
        className="max-w-xl",
        children=[
            a(href="/invoices", className="mb-4 inline-flex items-center gap-1 text-sm text-zinc-500 hover:text-zinc-950",
              children=[Icon("chevron-left", size="sm"), span("All invoices")]),
            div(
                className="rounded-xl border border-zinc-200 bg-white p-5 shadow-xs",
                children=[
                    div(
                        className="flex items-start justify-between gap-4",
                        children=[
                            div(children=[
                                h1(invoice["client"], className="text-lg font-semibold tracking-tight text-zinc-950"),
                                p(f"{invoice['id']} · Due {invoice['due']}", className="mt-0.5 text-sm text-zinc-500"),
                            ]),
                            Badge(invoice["status"], tone=TONES[invoice["status"]], dot=True),
                        ],
                    ),
                    p(money(invoice["amount"]), className="mt-6 text-3xl font-semibold tracking-tight tabular-nums text-zinc-950"),
                    p("Amount due", className="text-sm text-zinc-500"),
                ],
            ),
        ],
    )


@component
def Invoice(id: str):
    found = [invoice for invoice in INVOICES if invoice["id"] == id]
    return (InvoiceDetail(found[0]) if found else NotFound()) if account else SignInFirst()


@component
def Settings():
    return div(
        className="max-w-xl",
        children=[
            Heading("Settings", "Your account and how Ledger reaches you."),
            div(
                className="flex items-center gap-4 rounded-xl border border-zinc-200 bg-white p-5 shadow-xs",
                children=[
                    Avatar(account["name"], className=PLAIN),
                    div(children=[
                        p(account["name"], className="text-sm font-medium text-zinc-950"),
                        p(account["email"], className="text-sm text-zinc-500"),
                    ]),
                ],
            ),
        ],
    ) if account else SignInFirst()


@component
def Login():
    _, query = location()
    email, set_email = state("")
    password, set_password = state("")
    wrong, set_wrong = state(False)
    asked = query.get("next", "")

    def sign_in():
        if email.strip().lower() == DEMO["email"] and password == DEMO["password"]:
            set_password("")
            set_wrong(False)
            set_account({"name": DEMO["name"], "email": DEMO["email"]})
            # Back where you were going, in place of the sign-in page in the history.
            navigate(safe_next(asked), replace=True)
        else:
            set_wrong(True)

    def use_demo():
        set_email(DEMO["email"])
        set_password(DEMO["password"])
        set_wrong(False)
        # On to Sign in, so Enter or a click sends it.
        focus("sign-in")

    return div(
        className="mx-auto w-full max-w-sm py-6",
        children=[
            div(
                className="mb-6 text-center",
                children=[
                    h1("Sign in to Ledger", className="text-xl font-semibold tracking-tight text-zinc-950"),
                    p("Sign in to see that page." if asked else "Welcome back. Enter your details to continue.",
                      className="mt-1 text-sm text-zinc-500"),
                ],
            ),
            form(
                on_submit=sign_in,
                className="flex flex-col gap-4 " + PANEL,
                children=[
                    TextField(email, on_input=set_email, label="Email", type="email", autocomplete="username"),
                    TextField(password, on_input=set_password, label="Password", type="password", autocomplete="current-password"),
                    Alert("Couldn't sign you in", "That email and password don't match.", tone="error") if wrong else None,
                    Button("Sign in", type="submit", className="w-full", id="sign-in"),
                ],
            ),
            div(
                className="mt-5 flex flex-col items-center gap-3",
                children=[
                    p(
                        className="text-center text-xs text-zinc-500",
                        children=[span("Try "), span(DEMO["email"], className="font-mono text-zinc-800"), span(" with "),
                                  span(DEMO["password"], className="font-mono text-zinc-800")],
                    ),
                    Button("Use demo account", on_click=use_demo, variant="secondary", size="sm", icon="user"),
                ],
            ),
        ],
    )


@component
def NotFound():
    path, _ = location()
    return div(
        className="py-16 text-center",
        children=[
            p("404", className="text-sm font-semibold text-zinc-500"),
            h1("Page not found", className="mt-1 text-xl font-semibold tracking-tight text-zinc-950"),
            p(f"Nothing lives at {path}.", className="mt-1 text-sm text-zinc-500"),
        ],
    )


@component
def MenuLink(label: str, to: str):
    path, _ = location()
    here = path == to or (to != "/" and path.startswith(to + "/"))
    return a(
        href=to,
        aria_current="page" if here else None,
        className="block rounded-md px-2 py-1.5 text-sm font-medium whitespace-nowrap sm:px-2.5 "
        + ("bg-zinc-100 text-zinc-950" if here else "text-zinc-600 hover:text-zinc-950"),
        children=[span(label)],
    )


@component
def App():
    def sign_out():
        # Leave first, then forget the account: the page you were on is never shown signed out.
        navigate("/")
        set_account(None)

    return div(
        className="flex min-h-dvh w-full flex-col bg-zinc-50",
        children=[
            header(
                className="border-b border-zinc-200 bg-white",
                children=[
                    div(
                        className="mx-auto flex h-14 max-w-4xl items-center gap-2 px-4 sm:gap-4 sm:px-6",
                        children=[
                            a(href="/", className="flex items-center gap-2 text-sm font-semibold text-zinc-950", children=[
                                span("L", aria_hidden="true", className="grid size-7 place-items-center rounded-lg bg-zinc-900 text-xs font-semibold text-white"),
                                span("Ledger", className="hidden sm:inline"),
                            ]),
                            nav(
                                aria_label="Main",
                                className="min-w-0 flex-1 overflow-x-auto",
                                children=[ul(className="flex items-center gap-0.5", children=[
                                    # On a phone the logo is the way home, which leaves room for the rest.
                                    li(MenuLink(label, to), key=to, className="hidden sm:block" if to == "/" else None) for label, to in MENU
                                ])],
                            ),
                            div(
                                className="flex shrink-0 items-center gap-2",
                                children=[
                                    Avatar(account["name"], size="sm", className=PLAIN + " hidden sm:inline-flex"),
                                    Button("Sign out", on_click=sign_out, variant="ghost", size="sm"),
                                ],
                            )
                            if account
                            else a("Sign in", href="/login",
                                   className="shrink-0 rounded-lg bg-zinc-900 px-3 py-1.5 text-sm font-medium text-white hover:bg-zinc-800"),
                        ],
                    )
                ],
            ),
            main(
                className="mx-auto w-full max-w-4xl flex-1 px-4 py-8 sm:px-6",
                children=[
                    Router(
                        {
                            "/": Home,
                            "/pricing": Pricing,
                            "/login": Login,
                            "/invoices": Invoices,
                            "/invoices/<id>": Invoice,
                            "/settings": Settings,
                        },
                        not_found=NotFound,
                    ),
                ],
            ),
        ],
    )
