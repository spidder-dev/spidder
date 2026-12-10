from spidder import component, state, button


@component
def Counter():
    count, set_count = state(0)
    return button("Add", on_click=lambda e: set_count(count + 1))
