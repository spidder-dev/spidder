from spidder import component, span


@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className=f"bg-{tone}-100")


@component
def App():
    return Badge("New", color="green")
