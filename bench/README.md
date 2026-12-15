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

Chrome 158.0.8127.88, 12th Gen Intel(R) Core(TM) i5-12450H, 12 threads, 15 GB, linux, on mains power, powersave governor. 15 runs of each operation; the median, in milliseconds,
with the factor against plain JS in brackets (lower is better). 2026-12-15.

| Operation | plain JS | spidder | Solid 1.9.20 | Svelte 5.59.2 | React 19.3.1 |
|---|--:|--:|--:|--:|--:|
| create rows: creating 1,000 rows | 62.1 (1.00) | 63.2 (1.02) | 67.8 (1.09) | 64.1 (1.03) | 74.2 (1.19) |
| replace all rows: updating all 1,000 rows | 63.6 (1.00) | 70.0 (1.10) | 66.8 (1.05) | 67.8 (1.07) | 89.4 (1.41) |
| partial update: updating every 10th row for 1,000 rows, 4x slower CPU | 25.5 (1.00) | 26.5 (1.04) | 24.4 (0.96) | 30.9 (1.21) | 24.0 (0.94) |
| select row: highlighting a selected row, 4x slower CPU | 6.8 (1.00) | 7.9 (1.16) | 6.5 (0.96) | 8.5 (1.25) | 8.8 (1.29) |
| swap rows: swap 2 rows for table with 1,000 rows, 4x slower CPU | 33.7 (1.00) | 33.6 (1.00) | 32.8 (0.97) | 33.3 (0.99) | 255.0 (7.57) |
| remove row: removing one row, 2x slower CPU | 23.1 (1.00) | 22.5 (0.97) | 21.4 (0.93) | 21.5 (0.93) | 24.3 (1.05) |
| create many rows: creating 10,000 rows | 611.4 (1.00) | 664.9 (1.09) | 651.8 (1.07) | 643.9 (1.05) | 874.2 (1.43) |
| append rows to large table: appending 1,000 to a table of 1,000 rows | 65.0 (1.00) | 81.8 (1.26) | 67.3 (1.04) | 77.1 (1.19) | 85.6 (1.32) |
| clear rows: clearing a table with 1,000 rows, 4x slower CPU | 18.8 (1.00) | 24.2 (1.29) | 21.9 (1.16) | 22.8 (1.21) | 38.4 (2.04) |
| **Geometric mean of the factors** | **1.00** | **1.10** | **1.02** | **1.10** | **1.58** |

Run-to-run spread: the middle half of each cell's runs lies within 12% of its median (the median over all cells).

| Size and memory | plain JS | spidder | Solid 1.9.20 | Svelte 5.59.2 | React 19.3.1 |
|---|--:|--:|--:|--:|--:|
| JavaScript, minified and gzipped | 1.6 KB | 6.2 KB | 6.9 KB | 24.3 KB | 68.7 KB |
| JavaScript heap after loading | 1.20 MB | 1.24 MB | 1.24 MB | 1.35 MB | 1.68 MB |
| JavaScript heap with 1,000 rows | 1.45 MB | 2.56 MB | 2.29 MB | 2.79 MB | 3.83 MB |

What this shows, read with the spread in mind (differences under about 10%
are within the noise of these runs):

- **Overall, spidder is close to hand-written JavaScript**: 1.10 times its
  time on average, level with Svelte (1.10), a little behind Solid (1.02),
  and well ahead of React (1.58).
- **Where spidder is slowest: clearing the table (1.29) and appending to a
  large one (1.26).** These hold across runs: spidder's fastest clear is
  about plain JS's slowest. Both are list operations that create or dispose
  many rows at once, and they are the first places to look for speed.
- **Where it is level:** creating, swapping and removing rows, and the
  partial update, are within the noise of plain JS.
- **Size:** spidder's bundle is the smallest of the frameworks here, 6.2 KB
  gzipped, runtime included: it ships only the parts the app uses.
- **Memory:** with 1,000 rows on the page, spidder's JavaScript heap is 2.56
  MB, more than plain JS (1.45) and Solid (2.29), less than Svelte (2.79)
  and React (3.83). Each row keeps its live values and the wires to them.

The raw durations of every run are in [`results/latest.json`](results/latest.json).

## What these numbers are, and aren't

- **One machine, one browser.** The numbers above are from the machine and
  Chrome named over the table. Another machine gives other milliseconds;
  the factors against plain JS are likely to move less, but run it on yours
  before relying on that.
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
