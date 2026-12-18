from spidder import component, div, h1, p
from ui import Card

@component
def Home():
    return div(h1("Home", className="text-3xl"), Card("Welcome"))
