from spidder import component, state, div, p, button, span


@component
def PyRules():
    n, set_n = state(-7)

    return div(
        className="flex w-[24rem] max-w-full flex-col gap-3 font-mono text-sm",
        children=[
            div(
                className="flex items-center gap-3",
                children=[
                    button("−1", on_click=lambda: set_n(n - 1), className="size-7 rounded-md border border-white/15 text-white hover:bg-white/10"),
                    span(f"n = {n}", className="text-base font-semibold"),
                    button("+1", on_click=lambda: set_n(n + 1), className="size-7 rounded-md border border-white/15 text-white hover:bg-white/10"),
                ],
            ),
            p(f"n // 2        → {n // 2}"),
            p(f"n % 3         → {n % 3}"),
            p(f"round(n / 8, 2) → {round(n / 8, 2)}"),
            p(f"f\"{{n / 8:.2f}}\" → {n / 8:.2f}"),
            p(f"abs(n) ** 2   → {abs(n) ** 2}"),
            p(f"str(n)[::-1]  → {str(n)[::-1]!r}"),
        ],
    )
