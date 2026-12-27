from spidder import component, state, fetch, div, ul, li, span
from spidder.ui import AsyncView, Button, Card, Toast


@component
def Team():
    people, loading, error, reload = fetch("/learn-data/people.json")
    reloaded, set_reloaded = state(False)

    return div(
        className="flex w-[26rem] max-w-full flex-col gap-4 text-zinc-900",
        children=[
            Card(
                "Team",
                description="Loaded from /learn-data/people.json",
                # A Spinner while loading, an Alert on error, the list once it is here.
                children=AsyncView(
                    loading,
                    error,
                    label="Loading the team",
                    children=ul(
                        className="flex flex-col divide-y divide-zinc-100",
                        children=[
                            li(
                                span(person["name"], className="font-medium"),
                                span(person["role"], className="text-sm text-zinc-500"),
                                className="flex justify-between py-2",
                                key=person["id"],
                            )
                            for person in people
                        ],
                    ),
                ),
            ),
            Button("Reload", variant="secondary", on_click=lambda: (reload(), set_reloaded(True))),
            Toast("Reloaded the team", on_close=lambda: set_reloaded(False), seconds=2, tone="success")
            if reloaded
            else None,
        ],
    )
