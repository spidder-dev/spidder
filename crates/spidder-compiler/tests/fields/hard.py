"""Right code written to trip the checker."""
import json
from contextlib import suppress
from typing import Any, Generic, NotRequired, TypedDict, TypeVar, Union, cast

from somewhere import Unknown

from right import Customer, Line, Order
from spidder import component, div, fetch, p, state


class Cat(TypedDict):
    kind: str
    lives: int


class Dog(TypedDict):
    kind: str
    tricks: list[str]


def either(pet: Union[Cat, Dog]) -> str:  # 1: narrowed by a value
    return str(pet["lives"]) if pet["kind"] == "cat" else pet["tricks"][0]


def merged(order: Order) -> dict:  # 2: a new dict with more keys
    more = {**order, "open": True}
    return {"was": more["open"], "id": more["id"]}


def joined(order: Order) -> Any:  # 3: the | operator
    row = dict(order) | {"open": True}
    return row["open"]


def extended(order: Order) -> Any:  # 4: dict() makes a plain dict
    row = dict(order, open=True)
    return row["open"]


def dynamic(order: Order, key: str) -> Any:  # 5
    return [order[k] for k in ("id", "note") if k in order] + [order.get(key)]


def reused_name(order: Order, rows: list[dict]) -> Any:  # 6: a loop reuses the name
    first = order["id"]
    for order in rows:
        first = order["other"]
    return first


def nested(order: Order) -> Any:  # 7: an inner function's own parameter
    def label(order):
        return order["anything"]

    return label({"anything": 1})


def cast_away(order: Order) -> Any:  # 8
    return cast(dict, order)["legacy"]


def guarded(order: Order) -> Any:  # 9: an old field, looked for first
    return order["legacy"] if "legacy" in order else None


def parsed(text: str) -> Any:  # 10
    order = json.loads(text)
    return order["legacy"]


def pairs(orders: list[Order], people: list[Customer]) -> list[str]:  # 11
    return [f"{one['id']} {who['name']}" for one, who in zip(orders, people)]


def lookup(orders: list[Order]) -> str:  # 12: a dict of rows by id, then read
    by_id = {one["id"]: one for one in orders}
    return by_id[1]["customer"]["name"] + by_id.get(2, orders[0])["customer"]["name"]


def grouped(lines: list[Line]) -> dict[str, float]:  # 13: a plain dict of numbers
    sums: dict[str, float] = {}
    for line in lines:
        sums[line["class"]] = sums.get(line["class"], 0) + line["unit-price"]
    return sums


def walrus(orders: list[Order]) -> Any:  # 14
    return who["name"] if orders and (who := orders[0]["customer"]) else None


def untyped_then_typed(rows: list) -> Any:  # 15
    orders = rows
    return [one["whatever"] for one in orders]


def items(order: Order) -> list[str]:  # 16: a TypedDict's own items
    return [f"{key}={value}" for key, value in order.items()]


def sort_by_field(orders: list[Order], key: str) -> list[Order]:  # 17
    return sorted(orders, key=lambda one: str(one.get(key)))


def tried(order: Order) -> Any:  # 21: a missing field is caught
    try:
        return order["legacy"]
    except (ValueError, KeyError):
        return None


def suppressed(order: Order) -> Any:  # 22
    with suppress(KeyError):
        return order["legacy"]


def missing(order: Order) -> str:  # 23: a field that may be missing
    return f"{order['note']} {order.get('extra')} {order['customer']['city']}"


class Known(Unknown, TypedDict):  # 24: a base that isn't known
    id: int


class Open(TypedDict, extra_items=str):  # 25: any other field may be there
    id: int


class Empty(TypedDict, total=False):
    pass


def more(known: Known, opened: Open) -> Any:
    return known["whatever"], opened["whatever"]


T = TypeVar("T")


class Page(TypedDict, Generic[T]):  # 26
    items: list[T]


def paged(page: Page[Order], other: Page) -> Any:
    return page["items"][0]["whatever"], other["items"][0]["whatever"]


current: Order | None = None  # 27: a name that functions change


def change(rows: list[dict]) -> Any:
    global current
    current = rows[0]
    return current["whatever"]


def read() -> Any:
    return current["whatever"]


def later(order: Order, rows: list[dict]) -> Any:  # 28: changed before it is called
    row = order

    def show() -> Any:
        return row["whatever"]

    row = rows[0]
    return show()


def outer(held: Order) -> Any:  # 29
    def inner(rows: list[dict]) -> None:
        nonlocal held
        held = rows[0]

    inner([{}])
    return held["whatever"]


def kept(orders: list[Order], rows: list[dict]) -> Any:  # 30: a lambda's own default
    return [lambda one=row: one["whatever"] for row in rows], [lambda orders: orders["whatever"]]


def inside(orders: list[Order], rows: list[dict]) -> Any:  # 31: `:=` outlives its comprehension
    one = orders[0]
    [one := row for row in rows]
    return one["whatever"]


def matched(order: Order, thing: Any) -> Any:  # 32
    match thing:
        case {"order": order}:
            return order["whatever"]
        case [*order]:
            return order["whatever"]
        case str() as order:
            return order["whatever"]


def sorted(rows: list[Order]) -> list[dict]:  # 33: not Python's own
    return [{"whatever": row["id"]} for row in rows]


def own(rows: list[Order]) -> Any:
    return sorted(rows)[0]["whatever"]


def tuples(orders: list[Order], people: list[Customer]) -> Any:  # 34
    first, *rest = orders, people
    order, person = orders[0], people[0]
    order, person = person, order
    return rest[0]["whatever"], order["name"], person["id"]


def imported(order: Order) -> Any:  # 35: a name of this function's own
    from somewhere import order

    return order["whatever"]


def opened(order: Order) -> Any:  # 36
    with open("x") as order:
        return order["whatever"]


def failed(order: Order) -> Any:  # 37
    try:
        return None
    except ValueError as order:
        return order["whatever"]


def spread(orders: list[Order], order: Order) -> Any:  # 38
    return [{**order, "open": True}, *orders][0]["open"], {"id": 1, **order}["whatever"]


def instead(order: Order | None) -> Any:  # 39
    return (order or {"id": 0, "shown": True})["shown"]


Loop = Union["Loop", "Loop", list["Loop"]]  # 40: a type that names itself


def loop(one: Loop, two: "not a type", three: "Order[") -> Any:
    return one["whatever"], two["whatever"], three["whatever"]


def again(order: Order, rows: list[dict]) -> Any:  # 42: a parameter given another value
    while rows:
        print(order["whatever"])
        order = rows.pop()


def dealt(orders: list[Order], thing: Any) -> Any:  # 43: a loop's name, taken by a pattern
    for order in orders:
        match thing:
            case {"order": order}:
                return order["whatever"]


class Shop:  # 41
    order: Order

    def show(self, order: dict) -> Any:
        return self.order["whatever"], order["whatever"]


@component
def App():
    order, set_order = state(None)  # 18: state that starts empty
    picked, set_picked = state({"id": 1})  # 19: a plain dict in state
    data, loading, error = fetch("/api/x")
    totals = {"sum": 0, "count": 0} if data is None else data["totals"]  # 20
    return div(
        p(order["anything"]) if order else None,
        p(picked["id"], on_click=lambda: set_picked({**picked, "extra": 1})),
        p(str(totals["sum"])),
        p(error or ""),
    )
