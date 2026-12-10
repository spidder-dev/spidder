from spidder import component, span


@component
def Badge(label: str):
    return span(label)
