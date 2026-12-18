from spidder import component, div, h1, p, button, state
from ui import Card

@component
def Team(n: int):
    return p(f"{n} people", className="text-amber-700")

@component
def About():
    count, set_count = state(3)
    return div(h1("About"), Card("Us"), Team(count), button("More", id="more", on_click=lambda: set_count(count + 1)))
