# Benchmarks

How fast spidder's compiled output is, next to plain JavaScript and three
frameworks, on the [js-framework-benchmark](https://github.com/krausest/js-framework-benchmark)'s
table app: a table of rows that is created, replaced, updated, selected,
swapped, removed, appended to and cleared.

spidder's app is [`spidder/app.py`](spidder/app.py), written the way the
docs teach. The others are the benchmark's own implementations, unchanged
(see [`frameworks/README.md`](frameworks/README.md)). Every app renders the
same page, with the same stylesheet.

## Results

<!-- results -->

## What these numbers are, and aren't

- **One machine, one browser.** The numbers above are from the machine and
  Chrome named over the table. Another machine gives other numbers; the
  factors against plain JS move much less than the milliseconds.
- **Not the benchmark's official table.** The steps are the benchmark's
  (the same warm-up clicks, a forced garbage collection, and the same CPU
  slowdowns: 4x for partial update, select, swap and clear, 2x for remove),
  but the timing is simpler. The benchmark reads each duration from a Chrome
  performance trace, from the click to the end of the next paint. This
  times the same span from inside the page: from just before the click to
  just after the next frame is painted. Compare these numbers with each
  other, not with the official results.
- **Built here.** Each framework's app is bundled with esbuild in
  production mode, not with its webpack or rollup setup, so its size can
  differ a little from the official table's.
- **Checked as they run.** After every timed click the page is checked the
  way the benchmark checks it (the right rows, labels, selection and
  order), so an app that does the wrong thing fails instead of looking
  fast.
- **Taking turns.** The frameworks run one after another, one run each, so
  a machine that slows down partway (heat, power saving, another program)
  affects all of them alike. The spread line under the table says how noisy
  the runs were.

## Run them

You need Node.js and Google Chrome.

```sh
npm ci --prefix bench
node bench/build.mjs          # builds all five apps into bench/dist
node bench/run.mjs            # 15 runs of each operation; about 15 minutes
```

`--runs N` changes the number of runs, `--only spidder,vanillajs` picks
apps, `--ops "swap,remove"` picks operations, and `--headed` shows the
browser. Set `BENCH_CHROME_PATH` to use a Chrome that isn't the installed
one. The table is written to `bench/results/latest.md`, and every run's
duration to `bench/results/latest.json`.

For steady numbers: plug a laptop in, close what you can, and let the
machine sit idle while it runs.
