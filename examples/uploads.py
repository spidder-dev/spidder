"""Pick or drop photos, see them before they go, and upload them with
progress and a Cancel button.

Run the small server that receives them, then the app, pointed at it:

    python3 examples/api/photo_server.py
    spidder dev examples/uploads.py --api http://127.0.0.1:5000

Uploads on your own machine finish at once; to watch the progress bar,
throttle the network in the browser's DevTools (e.g. "Slow 4G").
"""

from spidder import component, state, post, preview, div, h1, p, ul, li, img, input, button, span, label


@component
def Uploads():
    files, set_files = state([])
    over, set_over = state(False)
    album, set_album = state("Holiday")
    # The fifth name is the upload's progress, 0 to 100.
    upload, uploading, error, answer, progress = post("/api/photos", then=lambda saved: set_files([]))

    return div(
        className="mx-auto mt-16 flex max-w-lg flex-col gap-4",
        children=[
            h1("Upload photos", className="text-2xl font-bold"),
            div(
                className="flex flex-col items-center gap-2 rounded-xl border-2 border-dashed p-8 text-center "
                + ("border-blue-500 bg-blue-50" if over else "border-slate-300"),
                on_dragenter=lambda: set_over(True),
                on_dragleave=lambda: set_over(False),
                # Dropped files can be of any type, so keep the images. A second
                # drop adds to the photos already chosen, skipping any already in.
                on_drop=lambda dropped: (
                    set_files(files + [f for f in dropped if f["type"].startswith("image/")
                                       and f["name"] not in [g["name"] for g in files]]),
                    set_over(False),
                ),
                children=[
                    p("Drop photos here, or"),
                    label(
                        className="cursor-pointer rounded bg-slate-900 px-3 py-1 text-white",
                        children=[
                            "choose files",
                            input(type="file", accept="image/*", multiple=True, className="hidden",
                                  on_change=lambda chosen: set_files(
                                  files + [f for f in chosen if f["name"] not in [g["name"] for g in files]])),
                        ],
                    ),
                ],
            ),
            p("No photos yet.", className="text-slate-500") if not files else ul(
                className="grid grid-cols-3 gap-2",
                children=[
                    li(
                        key=f["name"],
                        className="flex flex-col gap-1 text-xs",
                        children=[
                            # An address for the photo itself, freed when it goes. Its name is
                            # just below, so alt="" keeps a screen reader from saying it twice.
                            img(src=preview(f), alt="", className="aspect-square w-full rounded object-cover"),
                            span(f"{f['name']} · {f['size'] / 1024:.0f} KB", className="truncate"),
                            button("Remove", className="underline", disabled=uploading,
                                   on_click=lambda: set_files([g for g in files if g["name"] != f["name"]])),
                        ],
                    )
                    for f in files
                ],
            ),
            input(value=album, className="rounded border px-3 py-1",
                  on_input=lambda text: set_album(text)),
            div(
                className="flex gap-2",
                children=[
                    # A dict holding files goes as a form: what Flask's
                    # request.files or FastAPI's UploadFile read.
                    button(f"Upload {len(files)}", disabled=not files or uploading,
                           className="rounded bg-blue-600 px-3 py-1 text-white disabled:opacity-50",
                           on_click=lambda: upload({"album": album, "photos": files})),
                    button("Cancel", disabled=not uploading, className="rounded border px-3 py-1 disabled:opacity-50",
                           on_click=upload.cancel),
                ],
            ),
            div(
                className="h-2 overflow-hidden rounded bg-slate-200",
                children=[div(className="h-full bg-blue-600", style=f"width: {progress}%")],
            ) if uploading else None,
            p(f"Upload failed: {error}", className="text-red-600") if error else None,
            p(f"Saved {len(answer['saved'])} to {answer['album']}.", className="text-green-700") if answer else None,
        ],
    )
