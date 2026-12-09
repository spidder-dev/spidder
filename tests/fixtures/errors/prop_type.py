from spidder import component, state, span


@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className=f"bg-{tone}-100")


@component
def App():
    tags, set_tags = state(["new", "sale"])
    return Badge(tags)
