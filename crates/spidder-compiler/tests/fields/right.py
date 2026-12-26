"""Right code: nothing here may be marked."""
from typing import Any, NotRequired, Optional, TypedDict

from spidder import component, div, fetch, li, p, post, state, ul
from spidder.ui import Table


class Customer(TypedDict):
    name: str
    city: NotRequired[str]


class Order(TypedDict):
    id: int
    customer: Customer
    lines: "list[Line]"
    note: NotRequired[str | None]
    extra: NotRequired[dict[str, Any]]


Line = TypedDict("Line", {"class": str, "unit-price": float, "count": int})


class Rush(Order, total=False):
    by: str


def total(order: Order) -> float:
    return sum(line["unit-price"] * line["count"] for line in order["lines"])


def by_city(orders: list[Order]) -> dict[str, list[Order]]:
    groups: dict[str, list[Order]] = {}
    for order in orders:
        city = order["customer"].get("city", "nowhere")
        groups[city] = groups.get(city, []) + [order]
    return groups


def first(orders: list[Order], name: str) -> Optional[Order]:
    return next((one for one in orders if one["customer"]["name"] == name), None)


def renamed(order: Order) -> dict:
    row = {"title": order["customer"]["name"], "sum": total(order)}
    row["title"] = row["title"].upper()
    return row


def reused(orders: list[Order], people: list[Customer]) -> list[str]:
    out = []
    for one in orders:
        out.append(str(one["id"]))
    for one in people:
        out.append(one["name"])
    return out


def two_kinds(order: Order, plain: dict) -> Any:
    value: Any = order
    value = plain
    return value["whatever"]


def shadowed(order: Order, rows: list[dict]) -> list[Any]:
    return [order["anything"] for order in rows]


@component
def OrderRow(order: Order, picked: bool = False):
    customer = order["customer"]
    note = order.get("note") or "–"
    return li(f"{customer['name']} {note} {total(order):.2f}", p("picked") if picked else None)


@component
def Orders():
    data, loading, error = fetch("/api/orders")
    orders: list[Order] | None = data
    form, set_form = state(Customer(name=""))
    save, saving, failed, answer = post("/api/orders")
    made: Order | None = answer
    big = [one for one in orders or [] if total(one) > 100]
    ordered = sorted(orders or [], key=lambda one: one["customer"]["name"])
    top = max(orders, key=lambda one: one["id"]) if orders else None
    lines = [line for one in orders or [] for line in one["lines"]]
    rows = [{"id": one["id"], "sum": total(one)} for one in orders or []]
    return div(
        ul([OrderRow(one, picked=i == 0, key=one["id"]) for i, one in enumerate(ordered)]),
        [p(f"{city}: {len(group)}", key=city) for city, group in by_city(big).items()],
        [p(line["class"], key=line["class"]) for line in lines[:3]],
        p(top["customer"]["name"]) if top else None,
        p(made["customer"].get("city", "")) if made else None,
        p(str((orders or [])[0]["id"])) if orders else None,
        Table([{"key": "id", "label": "Order"}, {"key": "sum", "label": "Sum"}], rows),
        p(form["name"], on_click=lambda: set_form({**form, "name": "Asha"})),
        p("", on_click=lambda: save({"id": 1, "whatever": True})),
    )


empty: Order = {"id": 0, "customer": {"name": ""}, "lines": []}
rush: Rush = {**empty, "by": "noon"}
some: list[Customer] = [{"name": "a"}, {"name": "b", "city": "Pune"}]
