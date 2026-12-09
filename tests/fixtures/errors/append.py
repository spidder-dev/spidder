from spidder import component, state, button

@component
def Todos():
    todos, set_todos = state([])
    return button("Add", on_click=lambda: todos.append("milk"))
