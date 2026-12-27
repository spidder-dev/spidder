"""Split a bill: numbers someone types, a percentage they pick, and totals worked out from them.

Concepts: state, events from form fields, computed values.
"""

from spidder import button, component, div, h2, input, label, p, span, state

TIPS = [10, 15, 20, 25]


def money(amount):
    return f"${amount:,.2f}"


@component
def TipCalculator():
    bill, set_bill = state(84.0)
    tip, set_tip = state(15)
    people, set_people = state(2)

    # Computed values: worked out again whenever bill, tip or people change.
    amount = bill or 0
    tip_amount = amount * tip / 100
    total = amount + tip_amount
    each = total / people

    return div(
        className="mx-auto flex w-full max-w-sm flex-col gap-5 rounded-2xl bg-white p-6 shadow-sm ring-1 ring-zinc-950/5",
        children=[
            h2("Split the bill", className="text-lg font-semibold text-zinc-900"),
            label(
                className="flex flex-col gap-1.5 text-sm font-medium text-zinc-700",
                children=[
                    "Bill",
                    # A number field gives a number, or None while it is empty.
                    input(
                        type="number",
                        value=bill,
                        on_input=set_bill,
                        className="rounded-lg border border-zinc-300 px-3 py-2 text-base",
                    ),
                ],
            ),
            div(
                className="flex flex-col gap-1.5",
                children=[
                    span("Tip", className="text-sm font-medium text-zinc-700"),
                    div(
                        className="grid grid-cols-4 gap-2",
                        children=[
                            button(
                                f"{t}%",
                                key=t,
                                className="rounded-lg bg-zinc-900 py-2 text-sm font-medium text-white"
                                if t == tip
                                else "rounded-lg bg-zinc-100 py-2 text-sm font-medium text-zinc-700 hover:bg-zinc-200",
                                on_click=lambda: set_tip(t),
                            )
                            for t in TIPS
                        ],
                    ),
                ],
            ),
            div(
                className="flex items-center justify-between",
                children=[
                    span("People", className="text-sm font-medium text-zinc-700"),
                    div(
                        className="flex items-center gap-3",
                        children=[
                            button(
                                "−",
                                disabled=people == 1,
                                className="size-8 rounded-full bg-zinc-100 text-lg disabled:opacity-40",
                                on_click=lambda: set_people(people - 1),
                            ),
                            span(str(people), className="w-6 text-center font-semibold tabular-nums"),
                            button(
                                "+",
                                className="size-8 rounded-full bg-zinc-100 text-lg",
                                on_click=lambda: set_people(people + 1),
                            ),
                        ],
                    ),
                ],
            ),
            div(
                className="flex flex-col gap-2 rounded-xl bg-zinc-50 p-4 text-sm",
                children=[
                    div(className="flex justify-between text-zinc-600", children=[span("Tip"), span(money(tip_amount))]),
                    div(className="flex justify-between text-zinc-600", children=[span("Total"), span(money(total))]),
                    div(
                        className="flex justify-between border-t border-zinc-200 pt-2 text-base font-semibold text-zinc-900",
                        children=[span("Each person pays"), span(money(each))],
                    ),
                ],
            ),
            p("Type a bill to start." if not bill else f"{people} people, {tip}% tip.", className="text-xs text-zinc-500"),
        ],
    )
