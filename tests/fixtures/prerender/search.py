# Typing into a pre-rendered page before its code has loaded:
# tests/prerender-typing.mjs builds this and pages.py.
from spidder import component, state, div, input, select, option, p
from spidder.ui import RadioGroup

PEOPLE = [
    "Ada Lovelace, engineer",
    "Grace Hopper, engineer",
    "Alan Turing, researcher",
    "Margaret Hamilton, engineer",
    "Dieter Rams, designer",
    "Susan Kare, designer",
    "Linus Torvalds, engineer",
    "Katherine Johnson, mathematician",
]


@component
def Search():
    query, set_query = state("")
    team, set_team = state("eng")
    remote, set_remote = state(False)
    size, set_size = state("medium")
    found = [person for person in PEOPLE if query.lower() in person.lower()]
    return div(
        input(className="query", placeholder="Search by name or role", value=query, on_input=set_query),
        select(
            className="team",
            value=team,
            on_change=set_team,
            children=[option("Design", value="design"), option("Engineering", value="eng"), option("Research", value="research")],
        ),
        input(type="checkbox", className="remote", checked=remote, on_change=set_remote),
        # spidder-ui's radios call on_change on any change event, checked or not.
        RadioGroup(["small", "medium", "large"], size, set_size, label="Size"),
        p(f"{len(found)} people", className="count"),
        p(f"team {team}", className="team-out"),
        p("remote only" if remote else "anywhere", className="remote-out"),
        p(f"size {size}", className="size-out"),
    )
