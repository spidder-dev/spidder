from spidder import component, state, p

@component
def Panel():
    is_open, set_open = state(False)
    if is_open:
        return p("Open")
    return p("Closed")
