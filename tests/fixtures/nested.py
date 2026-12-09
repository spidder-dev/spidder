from spidder import component, state, div, p, button


@component
def Nested():
    outer, set_outer = state(True)
    inner, set_inner = state(True)
    effect, set_effect = state("shadow check")

    return div(
        button("outer", className="outer-btn", on_click=lambda: set_outer(not outer)),
        button("inner", className="inner-btn", on_click=lambda: set_inner(not inner)),
        p(effect, className="shadow"),
        # A branch whose root is itself a conditional. When `outer` closes, the
        # inner branch must disappear even if it was swapped after mounting.
        (p("inner A", className="ia") if inner else p("inner B", className="ib"))
        if outer
        else None,
    )
