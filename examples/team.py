"""Data from a server, and things that happen over time.

Run with `spidder dev examples/team.py`: the JSON files in examples/public/
play the server.
"""

from spidder import component, state, every, fetch, div, h1, p, ul, li, button
from spidder.ui import Alert, Badge, Button, Card, Stack


@component
def Clock():
    # A timer tied to the component: it stops by itself if the clock leaves.
    seconds, set_seconds = state(0)
    every(1, lambda: set_seconds(seconds + 1))
    return Badge(f"open for {seconds}s", tone="blue")


@component
def Member(member_id: int):
    # The URL reads `member_id`: picking someone else fetches again by itself.
    member, loading, error = fetch(f"/team/{member_id}.json")
    return Card(
        "Details",
        children=p("Loading...", className="text-sm text-slate-500")
        if loading
        else Alert("Could not load this person", tone="error", children=p(error))
        if error
        else p(member["bio"] if member else "", className="text-sm text-slate-700"),
    )


@component
def Team():
    team, loading, error, reload = fetch("/team.json")
    picked, set_picked = state(0)

    return div(
        className="mx-auto mt-12 flex max-w-lg flex-col gap-6 px-4",
        children=[
            Stack(horizontal=True, children=[h1("Team", className="text-2xl font-bold"), Clock()]),
            p("Loading the team...", className="text-slate-500")
            if loading
            else Alert("Could not load the team", tone="error", children=p(error))
            if error
            else ul(
                className="flex flex-col gap-1",
                children=[
                    li(
                        button(
                            f"{person['name']}, {person['role']}",
                            className="w-full rounded-lg px-3 py-2 text-left hover:bg-slate-100",
                            on_click=lambda: set_picked(person["id"]),
                        ),
                        key=person["id"],
                    )
                    for person in team
                ],
            ),
            Member(picked) if picked else p("Pick someone to see more.", className="text-sm text-slate-500"),
            Button("Reload", variant="secondary", on_click=reload),
        ],
    )
