# Dark mode: `theme = "auto"` follows the device until a visitor chooses;
# set_theme() keeps the choice. tests/theme.mjs opens it in a browser.
from spidder import button, component, div, p, set_theme, theme, theme_choice


@component
def App():
    dark = theme() == "dark"

    def follow_device():
        set_theme("auto")

    return div["min-h-screen bg-white text-zinc-900 dark:bg-zinc-900 dark:text-zinc-100"](
        p(f"Showing {theme()}", id="shown"),
        # What the visitor chose, "auto" too: a picker shows it ticked.
        p(f"Chose {theme_choice()}", id="choice"),
        button(
            "Light" if dark else "Dark",
            id="flip",
            on_click=lambda: set_theme("light" if dark else "dark"),
        ),
        button("Device", id="device", on_click=follow_device),
    )
