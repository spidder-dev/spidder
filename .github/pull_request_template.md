Closes #

<!-- The issue this closes, which must be assigned to you: see
https://github.com/spidder-dev/spidder/blob/main/CONTRIBUTING.md#the-rules -->

## What changed

<!-- What does this change, and why? For something people use, show the Python they write. -->

## How it's tested

<!-- The test that fails without this change: a Rust test, a browser fixture, or Python-semantics cases. -->

## Checklist

- [ ] The issue above is assigned to me
- [ ] This pull request changes nothing that issue doesn't need
- [ ] `cargo clippy --all-targets -- -D warnings`, `cargo test` and `./tests/run-browser.sh` pass
- [ ] Where Python and JavaScript disagree, the app does what Python does
- [ ] An app that works today still works, or gets a warning first ([the rule](https://github.com/spidder-dev/spidder/blob/main/STABILITY.md#warn-first))
- [ ] Docs that quote changed output are refreshed (`tools/sync-doc-snippets.py`)
- [ ] CHANGELOG.md has a line under `Unreleased`, if people using spidder would notice
