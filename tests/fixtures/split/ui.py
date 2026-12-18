from spidder import component, div, h2

@component
def Card(title: str):
    return div(h2(title), className="rounded-lg border p-4")
