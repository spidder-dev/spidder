"""A short quiz: one question at a time, the answer revealed, and a score at the end.

Concepts: state, conditional rendering, lists.
"""

from spidder import button, component, div, h2, p, span, state

QUESTIONS = [
    {"text": "What does spidder compile your Python to?", "options": ["Bytecode", "JavaScript", "WebAssembly", "C"], "answer": 1},
    {"text": "How often does a component's body run?", "options": ["On every change", "Once a second", "Once", "Never"], "answer": 2},
    {"text": "Which builds a new list instead of changing one?", "options": ["todos.append(x)", "todos + [x]", "todos.pop()", "todos.clear()"], "answer": 1},
    {"text": "What does key= give a list row?", "options": ["A colour", "A stable identity", "A click handler", "A tooltip"], "answer": 1},
]


@component
def Quiz():
    index, set_index = state(0)
    picked, set_picked = state(-1)
    score, set_score = state(0)

    finished = index >= len(QUESTIONS)
    # Stay on the last question while the score shows, so it is never read past the end.
    question = QUESTIONS[min(index, len(QUESTIONS) - 1)]
    answered = picked >= 0

    return div(
        className="mx-auto flex w-full max-w-md flex-col gap-5 rounded-2xl bg-white p-6 shadow-sm ring-1 ring-zinc-950/5",
        children=[
            div(
                className="flex flex-col items-center gap-3 py-6 text-center",
                children=[
                    h2(f"You scored {score} of {len(QUESTIONS)}", className="text-xl font-semibold text-zinc-900"),
                    p(
                        "Perfect." if score == len(QUESTIONS) else "Read the docs and try again.",
                        className="text-sm text-zinc-500",
                    ),
                    button(
                        "Try again",
                        className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white",
                        on_click=lambda: (set_index(0), set_picked(-1), set_score(0)),
                    ),
                ],
            )
            if finished
            else div(
                className="flex flex-col gap-4",
                children=[
                    span(f"Question {index + 1} of {len(QUESTIONS)}", className="text-xs font-medium tracking-wide text-zinc-500 uppercase"),
                    h2(question["text"], className="text-lg font-semibold text-zinc-900"),
                    div(
                        className="flex flex-col gap-2",
                        children=[
                            button(
                                option,
                                key=i,
                                disabled=answered,
                                className="rounded-lg border border-emerald-500 bg-emerald-50 px-4 py-2.5 text-left text-sm text-emerald-900"
                                if answered and i == question["answer"]
                                else (
                                    "rounded-lg border border-red-400 bg-red-50 px-4 py-2.5 text-left text-sm text-red-900"
                                    if i == picked
                                    else "rounded-lg border border-zinc-200 px-4 py-2.5 text-left text-sm text-zinc-800 hover:border-zinc-400 disabled:hover:border-zinc-200"
                                ),
                                on_click=lambda: (set_picked(i), set_score(score + (1 if i == question["answer"] else 0))),
                            )
                            for i, option in enumerate(question["options"])
                        ],
                    ),
                    div(
                        className="flex items-center justify-between",
                        children=[
                            span(
                                ("Right!" if picked == question["answer"] else "Not quite.") if answered else "Pick an answer.",
                                className="text-sm text-zinc-500",
                            ),
                            button(
                                "Next" if index < len(QUESTIONS) - 1 else "See score",
                                disabled=not answered,
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-30",
                                on_click=lambda: (set_index(index + 1), set_picked(-1)),
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
