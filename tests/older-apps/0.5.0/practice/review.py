"""A review form: one StarRating component used three times, an average worked out from them,
and a thank-you once it is sent.

Concepts: components and props, callbacks, conditional rendering.
"""

from typing import Callable

from spidder import button, component, div, h2, label, p, span, state, textarea

LIMIT = 140


@component
def StarRating(label_text: str, value: int, on_rate: Callable[[int], None]):
    return div(
        className="flex items-center justify-between",
        children=[
            span(label_text, className="text-sm text-zinc-700"),
            div(
                className="flex gap-0.5",
                children=[
                    button(
                        "★",
                        key=n,
                        aria_label=f"{n} of 5",
                        className="text-2xl leading-none text-amber-400" if n <= value else "text-2xl leading-none text-zinc-300 hover:text-amber-200",
                        on_click=lambda: on_rate(n),
                    )
                    for n in range(1, 6)
                ],
            ),
        ],
    )


@component
def Review():
    food, set_food = state(0)
    service, set_service = state(0)
    price, set_price = state(0)
    comment, set_comment = state("")
    sent, set_sent = state(False)

    rated = [r for r in [food, service, price] if r > 0]
    average = sum(rated) / len(rated) if rated else 0
    left = LIMIT - len(comment)
    ready = len(rated) == 3 and left >= 0

    return div(
        className="mx-auto flex w-full max-w-sm flex-col gap-4 rounded-2xl bg-white p-6 shadow-sm ring-1 ring-zinc-950/5",
        children=[
            div(
                className="flex flex-col items-center gap-2 py-6 text-center",
                children=[
                    span("★" * round(average), className="text-3xl text-amber-400"),
                    h2("Thanks for your review!", className="text-lg font-semibold text-zinc-900"),
                    p(f"You gave {average:.1f} out of 5 on average.", className="text-sm text-zinc-500"),
                    button(
                        "Write another",
                        className="mt-2 text-sm text-zinc-500 underline",
                        on_click=lambda: (set_food(0), set_service(0), set_price(0), set_comment(""), set_sent(False)),
                    ),
                ],
            )
            if sent
            else div(
                className="flex flex-col gap-4",
                children=[
                    div(
                        className="flex items-baseline justify-between",
                        children=[
                            h2("Rate your visit", className="text-lg font-semibold text-zinc-900"),
                            span(f"{average:.1f} average" if rated else "Not rated yet", className="text-sm text-zinc-500"),
                        ],
                    ),
                    # Three uses of one component. Each tells the form what was picked; the form keeps it.
                    StarRating("Food", food, on_rate=set_food),
                    StarRating("Service", service, on_rate=set_service),
                    StarRating("Price", price, on_rate=set_price),
                    label(
                        className="flex flex-col gap-1.5 text-sm text-zinc-700",
                        children=[
                            "Anything to add?",
                            textarea(
                                value=comment,
                                on_input=set_comment,
                                rows="3",
                                className="rounded-lg border border-zinc-300 px-3 py-2 text-sm",
                            ),
                            span(
                                f"{left} characters left",
                                className="self-end text-xs text-red-600" if left < 0 else "self-end text-xs text-zinc-400",
                            ),
                        ],
                    ),
                    button(
                        "Send review",
                        disabled=not ready,
                        className="rounded-lg bg-zinc-900 py-2.5 text-sm font-medium text-white disabled:opacity-30",
                        on_click=lambda: set_sent(True),
                    ),
                ],
            ),
        ],
    )
