## Writing this app with spidder

This app is written in spidder: Python components, compiled to JavaScript. spidder is newer than most AI tools' knowledge of it. Read its docs before you write code, and don't guess from React or Streamlit.

The docs are built into the `spidder` command and match the installed version:

```sh
spidder docs                 # every page and component, by name
spidder docs forms Select    # print pages, or a component's parameters
spidder docs upload          # any other word: the pages that mention it
```

Start with `spidder docs components-and-props lists forms`. For data from a server, read `lifetime-and-data`. For several pages, read `pages`.

If the command isn't found, it is in the project's environment: `.venv/bin/spidder`, or `uv run spidder`.

### Before you say it's done

1. Run `spidder check`. Fix every error and warning, and run it again until it says there are no problems. It shows one error per component at a time, so one clean fix is not the end.
2. Write tests in `tests/` for what the app must do, as a person would use it (`spidder docs testing`). Run `spidder test` until they pass.
3. Run `spidder build`, to see that the app builds.

### What is different here

```python
from spidder import button, component, div, input, li, state, ul


@component
def Names():
    names, set_names = state([])
    text, set_text = state("")

    def add():
        if text.strip():
            set_names(names + [text.strip()])
            set_text("")

    return div(
        input(value=text, on_input=set_text, aria_label="Name"),
        button("Add", on_click=add, className="rounded bg-blue-600 px-4 py-2 text-white"),
        ul([li(name, key=i) for i, name in enumerate(names)]),
    )
```

- A component's body runs once. Nothing re-runs: each value updates only the places that show it.
- The page starts with the last component in `app.py`. Put `App` at the end, below the components it uses.
- Change state only through its setter, with a new value: `set_names(names + [name])`, never `names.append(name)`.
- `on_input` and `on_change` give the new value itself, not an event.
- A component ends with one `return`. Choose what shows inside it: `p("Loading") if loading else ul(...)`.
- Write Tailwind classes whole. A class put together from pieces, such as `f"bg-{color}-100"`, gets no CSS in a build.
- `style` takes a dict: `style={"font_size": 20, "color": color}`. A number is pixels. Use it for a value worked out in Python, or for an app without Tailwind classes.
- Packages such as pandas can't run in the browser. Keep them on a server, and read its data with `fetch`.
