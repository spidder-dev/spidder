from spidder import component, button


@component
def Stepper(on_step: callable):
    return button("Add five", id="step", on_click=on_step)
