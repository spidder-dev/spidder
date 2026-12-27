# tailwind-finder

Tailwind CSS's own class-name finder: it reads an app and lists every name in
it that could be a class. spidder uses it to make an app's CSS without
Tailwind's program (`crates/spidder-compiler/src/cli/tailwind/inside.rs`, only
with the `tailwind-inside` feature).

The files are copies of `crates/oxide/src` in
[Tailwind's repository](https://github.com/tailwindlabs/tailwindcss), of the
release spidder pins, unchanged. A finder of our own would find almost the
same names, and an app's CSS has to be exactly the same.

Tailwind has it inside `tailwindcss-oxide`, which isn't published as a crate,
and which also looks for an app's files, and so needs 30 packages that spidder
doesn't. Only `Cargo.toml`, `src/lib.rs` and `src/extractor/pre_processors/mod.rs`
are ours.

```sh
python3 tools/tailwind-finder.py --check   # every copy is Tailwind's own file
python3 tools/tailwind-finder.py           # copy them again, after changing VERSION
```

`../classification-macros` is a macro the finder is written with, copied in the
same way.
