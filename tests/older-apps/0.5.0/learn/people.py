from spidder import component, state, fetch, div, p, button, ul, li, span


@component
def Details(person_id: int):
    # The URL reads `person_id`, so picking someone else fetches again by itself.
    person, loading, error, reload = fetch(f"/learn-data/people/{person_id}.json")
    return div(
        className="w-full rounded-lg bg-white/5 p-4 text-sm",
        children=[
            p("Loading...", className="text-zinc-400")
            if loading
            else p(f"Could not load: {error}", className="text-red-400")
            if error
            else p(person["bio"] if person else "", className="text-zinc-200"),
            button("Reload", className="mt-3 text-xs text-red-400 underline", on_click=lambda: reload()),
        ],
    )


@component
def People():
    people, loading, error = fetch("/learn-data/people.json")
    picked, set_picked = state(0)

    return div(
        className="flex w-96 max-w-full flex-col gap-3",
        children=[
            p("Loading the team...", className="text-sm text-zinc-400")
            if loading
            else p(f"Could not load the team: {error}", className="text-sm text-red-400")
            if error
            else ul(
                className="flex flex-col gap-1",
                children=[
                    li(
                        button(
                            span(person["name"], className="text-white"),
                            span(person["role"], className="text-xs text-zinc-500"),
                            className="flex w-full items-center justify-between rounded-lg border border-white/10 px-3 py-2 text-left text-sm",
                            on_click=lambda: set_picked(person["id"]),
                        ),
                        key=person["id"],
                    )
                    for person in people
                ],
            ),
            Details(picked) if picked else p("Pick someone to load their details.", className="text-sm text-zinc-500"),
        ],
    )
