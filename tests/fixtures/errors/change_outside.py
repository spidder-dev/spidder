from spidder import component, p


def add_total(items):
    items.append(sum(items))
    return items


@component
def Totals():
    return p(str(add_total([1, 2])))
