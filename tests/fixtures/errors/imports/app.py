from spidder import component, div

from ui import Badg


@component
def App():
    return div(Badg("New"))
