# Older apps

Apps written for earlier releases of spidder, kept as they were. On every
change, `node tests/older-apps.mjs` checks that each one still builds and
that its own tests still pass. If one stops working, so would apps that
people have made.

| Folder | What it holds |
|---|---|
| `0.1.0` | The examples of the first release |
| `0.5.0` | The apps of the website's Learn and Practice pages, in the oldest version there is |
| `0.19.1` to `0.23.2` | Each recipe of the website's Cookbook in its oldest version, with its tests |
| `0.24.0` | The same recipes as they were in 0.24.0, where they had changed; and `number-as-text`, which does what spidder now warns about |

A folder is named after the release its apps were written for. The apps in
`0.1.0` and `0.5.0` have no tests, so only building them is checked.

## When one fails

**Don't edit the app.** It is right: it worked. Change what you are making:

1. Can the new behaviour live beside the old one? Then keep both.
2. If the old way must go, let it work and give a warning that says what to
   write instead. [STABILITY.md](../../STABILITY.md) says how long.
3. If the app relied on a bug, where spidder did something other than Python
   does, the app may change. Say so in the pull request, and in the CHANGELOG
   under **Fixed**.

## Adding one

When a release adds something people will use, add an app that uses it, with
tests, in a folder named after that release. An app that does something odd
that works today is worth more here than a tidy one. Leave the older ones as
they are.
