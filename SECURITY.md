# Security

## Reporting a problem

Please don't report a security problem in a public issue. Report it privately instead:

- on GitHub, through **[Report a vulnerability](https://github.com/spidder-dev/spidder/security/advisories/new)** (the Security tab of this repository), or
- by email to **thecodeheist01@gmail.com**.

Say what is affected, which version (`spidder --version` names it), and how to reproduce the problem. We'll reply as soon as we can, keep you updated until it's fixed, and credit you in the release notes unless you'd rather not be named.

## What counts

spidder writes the JavaScript that runs in the browsers of everyone who uses an app built with it, and its tools run on developers' machines. Examples of problems worth a private report:

- compiled code that puts text into the page as HTML, so that a user's input could run a script;
- compiled code that sends data somewhere the app didn't ask it to;
- `spidder dev` serving files from outside the project, or accepting requests from other machines when it shouldn't;
- anything in this repository's release process that could let someone publish a package that isn't ours.

Problems in `spidder.ui`'s components can be reported the same way, or to [spidder-dev/components](https://github.com/spidder-dev/components/security/advisories/new).

## What spidder does for you

- **Text is text.** Everything an app shows is written as text or as an attribute's value, never as HTML: the runtime has no `innerHTML`, `eval` or `new Function`. A user's input can't become markup.
- **Only known attributes.** An element takes a fixed list of attributes, plus `aria_` and `data_` ones. There is no way to write `onclick="..."`, `srcdoc` or a `<script>`, `<object>` or `<embed>` element from Python. An `<iframe>` takes `sandbox`, and its address is checked like any other.
- **No `javascript:` addresses.** A literal one in an address (`href=`, `src=`, `poster=`, `cite=`, an SVG `image` or `use`) is a compile error. One worked out while the app runs (text a user typed, an answer from a server) is left off the link, and `navigate()` refuses one. Browsers read `" Java\tScript:"` as one too, and so does spidder.
- **`spidder dev` stays on your machine.** It listens on 127.0.0.1 only, serves `public/` without following `..` or links out of it, and answers only requests for localhost's names, so another website can't read your app by pointing its own name at your machine (DNS rebinding). For a forwarded address, `spidder dev --allow-host NAME`.
- **`spidder api` doesn't trust the description it reads.** The Python file it makes holds types and address functions only: names must be plain ones, no other text is copied, an address can't lead to another server, and the finished file is read back and refused if it holds anything else. Defaults, headers and keys in the description are never copied. It asks no server for anything, and replaces only a file it made. `spidder api backend.main:app` runs the backend's code to read its description: only for a target you type in that form, never through a shell, and never from `spidder dev` or `build`.
- **A build downloads and runs nothing for its CSS.** Tailwind is inside spidder. Its JavaScript runs in a small engine, QuickJS, that has no way to open a file or reach the network: it gets the class names and the theme, and gives back CSS. Only if you set `SPIDDER_TAILWIND` does `spidder build` run a Tailwind program, the one you name.
- **Releases are built in CI and published without a stored token**, through PyPI's trusted publishing, by actions pinned to exact commits.

What stays your responsibility, as in any framework:

- **`@js` and `use=` run your JavaScript as it is.** Code you call there can do anything JavaScript can, including writing HTML.
- **`navigate()` and links go where the value says.** If an address comes from a user (`?next=` after a login, say), check it is one of your own pages before sending people there.
- **`style=` from a user** can change how the page looks; don't pass one through unchecked.
- **What the server accepts.** Checks in the browser help people fill in a form; your API still has to check every request itself.

## Security review, December 2026

Before the repository opens, we reviewed the compiled code and runtime, `spidder dev`, `spidder build`'s download, the release pipeline and the dependencies. Found and fixed (released in 0.9.1):

- **`javascript:` addresses ran.** In 0.9.0 and earlier, `a(href=value)` and `navigate(value)` passed a `javascript:` address through, so an address from user input could run code when the link was followed. Fixed as described above.
- **`spidder dev` answered any host name**, which a website could use to read the app under development through DNS rebinding. It now answers localhost only.
- **CI** used actions by tag, which their owners can move; they are pinned to commits now, and checkouts no longer keep the job's token where no step needs it.

Checked and found sound: text and attribute writes, the attribute allow-list, `public/` file serving (including links pointing out of it), the dev error page's escaping, the Tailwind checksum, trusted publishing, and every Rust dependency in `Cargo.lock` against the RustSec and OSV advisory databases (no known advisories).

## Supported versions

Fixes go into the newest release of [spidder](https://pypi.org/project/spidder/). `pip install -U spidder` gets it.
