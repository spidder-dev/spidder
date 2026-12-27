"""A book finder: a list loaded from a server, filtered as you type, and details loaded for
the book you pick.

The server is played by JSON files: books.json, and books/1.json to books/6.json.

Concepts: fetching data, lists, conditional rendering.
"""

from spidder import button, component, div, fetch, h2, h3, input, li, p, span, state, ul
from spidder.ui import AsyncView, Badge

GENRES = ["All", "Fiction", "Science", "History"]


@component
def BookDetails(book_id: int):
    # The URL reads book_id: pick another book and it fetches again by itself.
    book, loading, error = fetch(f"/practice/books/{book_id}.json")
    return div(
        className="rounded-xl bg-zinc-50 p-4",
        children=[
            AsyncView(
                loading,
                error,
                label="Loading the book",
                children=div(
                    className="flex flex-col gap-1.5",
                    children=[
                        h3(book["title"] if book else "", className="font-semibold text-zinc-900"),
                        span(f"{book['author']}, {book['year']}" if book else "", className="text-xs text-zinc-500"),
                        p(book["summary"] if book else "", className="text-sm leading-relaxed text-zinc-700"),
                    ],
                ),
            ),
        ],
    )


@component
def BookFinder():
    books, loading, error = fetch("/practice/books.json")
    query, set_query = state("")
    genre, set_genre = state("All")
    picked, set_picked = state(0)

    shown = [
        b
        for b in (books or [])
        if query.strip().lower() in b["title"].lower() and (genre == "All" or b["genre"] == genre)
    ]

    return div(
        className="mx-auto flex w-full max-w-md flex-col gap-4 rounded-2xl bg-white p-6 shadow-sm ring-1 ring-zinc-950/5",
        children=[
            h2("Books", className="text-lg font-semibold text-zinc-900"),
            input(
                value=query,
                on_input=set_query,
                placeholder="Search titles",
                className="rounded-lg border border-zinc-300 px-3 py-2 text-sm",
            ),
            div(
                className="flex flex-wrap gap-1.5",
                children=[
                    button(
                        g,
                        key=g,
                        className="rounded-full bg-zinc-900 px-3 py-1 text-xs font-medium text-white"
                        if g == genre
                        else "rounded-full bg-zinc-100 px-3 py-1 text-xs text-zinc-600 hover:bg-zinc-200",
                        on_click=lambda: set_genre(g),
                    )
                    for g in GENRES
                ],
            ),
            AsyncView(
                loading,
                error,
                label="Loading books",
                children=p("No books match.", className="py-3 text-center text-sm text-zinc-500")
                if not shown
                else ul(
                    className="flex flex-col gap-1",
                    children=[
                        li(
                            key=b["id"],
                            children=[
                                button(
                                    className="flex w-full items-center justify-between gap-3 rounded-lg bg-zinc-100 px-3 py-2 text-left"
                                    if b["id"] == picked
                                    else "flex w-full items-center justify-between gap-3 rounded-lg px-3 py-2 text-left hover:bg-zinc-50",
                                    on_click=lambda: set_picked(b["id"]),
                                    children=[
                                        span(b["title"], className="text-sm text-zinc-900"),
                                        Badge(b["genre"], tone="blue" if b["genre"] == "Science" else ("amber" if b["genre"] == "History" else "indigo")),
                                    ],
                                ),
                            ],
                        )
                        for b in shown
                    ],
                ),
            ),
            BookDetails(picked) if picked else p("Pick a book to read about it.", className="text-sm text-zinc-500"),
        ],
    )
