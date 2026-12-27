def money(amount, places=2):
    rounded = round(amount, places)
    return "$" + f"{rounded:,.2f}"
