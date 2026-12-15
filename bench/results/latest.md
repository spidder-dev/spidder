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
