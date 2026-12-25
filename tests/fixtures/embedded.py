"""Components that read the address, for a page that isn't spidder's own."""

from spidder import button, component, div, location, navigate, span


@component
def Sorted():
    # Reads the query, as a DataTable that keeps its view in the link does.
    _, query = location()
    return div(
        span(query.get("sort", "none"), className="sort"),
        button("Sort", className="by-total", on_click=lambda: navigate("?sort=total", scroll=False)),
    )


@component
def Where():
    # Reads the path too, as a menu that marks its link does.
    path, _ = location()
    return div(span(path, className="path"))
