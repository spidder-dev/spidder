# download() in a real browser: tests/browser/saving.html, against
# tests/serve.py's /api/file.
from spidder import component, state, download, div, button, p


@component
def Saving(address: str, token: str):
    runs, set_runs = state([])
    save, saving, error, saved = download(address, headers={"Authorization": f"Bearer {token}"}, then=lambda name: set_runs([*runs, name]))
    named, naming, name_error = download(address, name=f"{token}.csv")
    return div(
        button("Save", id="save", on_click=save, disabled=saving),
        button("Named", id="named", on_click=lambda: named()),
        button("Cancel", id="cancel", on_click=save.cancel),
        p("saving" if saving else "idle", id="state"),
        p(error or "none", id="error"),
        p(saved or "none", id="saved"),
        p(", ".join(runs), id="runs"),
        p(name_error or "none", id="name-error"),
    )
