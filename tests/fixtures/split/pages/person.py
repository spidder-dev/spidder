from spidder import component, h1

@component
def Person(id: str):
    return h1(f"Person {id}", className="person")
