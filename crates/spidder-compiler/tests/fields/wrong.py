"""Wrong code: a comment names the fields that aren't there."""
from typing import Callable, Optional

from spidder import component, div, fetch, li, p, post, state, ul
from spidder.ui import BarChart, Donut, ScatterChart, Table

from right import Customer, Line, Order, by_city, first, total


def summed(order: Order) -> float:
    return sum(line["price"] * line["count"] for line in order["lines"])  # price


def cities(orders: list[Order]) -> list[str]:
    out = []
    for order in orders:
        out.append(order["customer"]["town"])  # town
    return out


def lookup(orders: list[Order]) -> str:
    one = first(orders, "Asha")
    return one["custmer"]["name"] if one else ""  # custmer


@component
def Row(order: Order):
    customer = order["customer"]
    return li(customer["nmae"], order.get("notes", ""))  # nmae notes


@component
def Orders():
    data, loading, error = fetch("/api/orders")
    orders: list[Order] | None = data
    form, set_form = state(Customer(name=""))
    save, saving, failed, answer = post("/api/orders")
    made: Order | None = answer
    big = [one for one in orders or [] if one["totl"] > 100]  # totl
    ordered = sorted(orders or [], key=lambda one: one["date"])  # date
    names = {one["id"]: one["customer"]["nam"] for one in orders or []}  # nam
    return div(
        ul([Row(one, key=one["idd"]) for one in ordered]),  # idd
        [p(str(group[0]["iid"]), key=city) for city, group in by_city(big).items()],  # iid
        p(made["cust"]["name"]) if made else None,  # cust
        p(str(orders[0]["idx"])) if orders else None,  # idx
        Table([{"key": "id", "label": "Order"}, {"key": "sum", "label": "Sum"}], orders or []),  # sum
        p(form["naem"], on_click=lambda: set_form({**form, "nmae": "Asha"})),  # naem nmae
        p("", on_click=lambda: set_form({"city": "Pune"})),
        Row({"id": 1, "customer": {"name": "a"}}),
    )


empty: Order = {"id": 0, "customer": {"nme": ""}, "lines": []}  # nme
some: list[Customer] = [{"name": "a"}, {"nam": "b"}]  # nam
line: Line = {"class": "a", "unit_price": 1.0, "count": 1}  # unit_price
type Orders = list[Order]
People = list[Customer]


def named(orders: Orders, people: "People | None") -> list:
    return [orders[0]["idd"], (people or [])[0]["nmae"]]  # idd nmae


def written(order: Order, draft: Customer) -> None:
    order["totl"] = 1  # totl
    draft["cty"] = "Pune"  # cty
    order["customer"] = {"name": "a", "cty": "Pune"}  # cty
    order["lines"].append({"clas": "a"})  # clas
    del order["nte"]  # nte
    draft.update({"nam": "b"})  # nam


def ways(orders: list[Order]) -> list:
    rows = list(filter(lambda one: one["idd"], orders))  # idd
    rows.sort(key=lambda one: one["iid"])  # iid
    last = rows.pop()
    best = min(orders, key=lambda one: one["idx"], default=None)  # idx
    for i, (one, two) in enumerate(zip(orders, rows[1:])):
        print(i, one["totl"], two["note"], two["nte"])  # totl nte
    while (row := rows[0]) and row["opn"]:  # opn
        break
    if len(rows) > 1 and rows[1]["opn"]:  # opn
        return []
    by_id = {one["id"]: one for one in orders}
    return [by_id[1]["idd"], best["idd"] if best else last["iid"], {**orders[0]}, *[one["a"] for one in orders]]  # idd idd iid a


def looked(order: Order) -> str:
    """Looking for one field says nothing of another, or outside the function."""
    if "note" in order:
        return order["nte"]  # nte
    try:
        return order["idd"]  # idd
    except ValueError:
        return order["iid"]  # iid


def guard(order: Order) -> None:
    print(order["old"] if "old" in order else "")


def unguarded(order: Order) -> None:
    print(order["old"])  # old


@component
def Charts(orders: list[Order], on_pick: Callable[[Order], None], many: tuple[Order, ...]):
    columns = [{"key": "id"}, {"key": "nte"}]  # nte
    return div(
        Table(columns, orders),
        Table(rows=orders, columns=[{"key": "whatever"}], cell=lambda row, key: None),
        BarChart(orders, "id", ["note", "totl"]),  # totl
        Donut(orders, name="nte", value="id", label="Whatever"),  # nte
        ScatterChart(orders, x="id", y="id", group=""),
        p("", on_click=lambda: on_pick({"idd": 1})),  # idd
        p(str(many[0]["idd"]), key="whatever"),  # idd
        [p(f"{one['idd']:>{one['iid']}}", key=str(one["id"])) for one in orders],  # idd iid
    )
