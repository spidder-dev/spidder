# A component that saves a file, for test_files.py.
from spidder import component, download, div, button, p


@component
def Report():
    save, saving, error, saved = download("/files/report%202026.csv", headers={"X-Team": "sales"})
    return div(
        button("Save", on_click=save, disabled=saving),
        p(saved or error or "not yet", className="saved"),
    )
