# Characterizing the advanced Ulam-Warburton automaton

This page answers the README TODO "characterize the number of on cells for each
type of the advanced UW automaton". Every combination of wait time 0 to 6 and
death time 1 to 6 was run for 256 generations from the original five-cell plus
seed, on an unbounded grid, with:

```sh
cargo run --release -- characterize --max-wait 6 --max-death 6 --steps 256 \
    --csv docs/data/characterization.csv
```

The full generation-by-generation history is in
[`data/characterization.csv`](data/characterization.csv) and the chart is drawn by
[`plot_population.py`](plot_population.py).

![Cells on per generation for four combinations](images/population.png)

## What stands out

* **Nothing dies out, and the edge always grows at one cell per generation.**
  Every combination ends 515 cells wide after 256 generations (2 × 256 + 3), the
  same speed as the classic Ulam-Warburton automaton. The timers change what
  happens inside the diamond, not how fast it spreads.
* **Wait times 0 and 1 behave identically.** A cell that dies can never turn back
  on in the same generation, so a one-generation wait changes nothing.
* **Wait 2 matches waits 0 and 1 whenever the death time is odd** (1, 3 and 5).
  With an even death time, wait 2 gives a slightly larger population.
* **Death time 1 with a wait of 2 or less collapses at every power of two.** The
  population swells to a large spike and then drops back to just 20 cells at
  generations 8, 16, 32, 64, 128 and 256, then regrows the same way. That is the
  blue line in the chart, and the "late minimum" of 20 in the table. A wait of 3
  or more breaks this cycle.
* **Among death time 1, the wait time matters a lot.** Wait 4 is the sparsest
  (about 5% of the bounding box on at the end), wait 3 the fullest (about 12%).
* **From death time 2 up, the wait time hardly matters and longer lives fill more.**
  The final density climbs from about 0.16 at death 2 to about 0.22 at death 6,
  for every wait time.
* **Everything pulses.** Even the steady-looking combinations swing between
  roughly a third of and well over their average size every few generations,
  which is why the table shows both the final count and the mean of the last 64
  generations.

## Summary table

Columns: the population at generation 256, the mean over the last 64
generations, the smallest population in the second half of the run, the largest
population and when it happened, when the pattern died out, the width of the
final bounding box, and the fraction of that box that is on.

| wait | death | final on | mean on, last 64 | late minimum | peak on (gen) | died out at | final width | final density |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 1 | 20 | 7811 | 20 | 81920 (254) | never | 515 | 0.000 |
| 0 | 2 | 42876 | 33401 | 10028 | 47184 (253) | never | 515 | 0.162 |
| 0 | 3 | 48288 | 34456 | 10252 | 52948 (254) | never | 515 | 0.182 |
| 0 | 4 | 51436 | 35307 | 11900 | 52348 (255) | never | 515 | 0.194 |
| 0 | 5 | 53448 | 34845 | 11632 | 58768 (254) | never | 515 | 0.202 |
| 0 | 6 | 58684 | 37441 | 11204 | 61068 (255) | never | 515 | 0.221 |
| 1 | 1 | 20 | 7811 | 20 | 81920 (254) | never | 515 | 0.000 |
| 1 | 2 | 42876 | 33401 | 10028 | 47184 (253) | never | 515 | 0.162 |
| 1 | 3 | 48288 | 34456 | 10252 | 52948 (254) | never | 515 | 0.182 |
| 1 | 4 | 51436 | 35307 | 11900 | 52348 (255) | never | 515 | 0.194 |
| 1 | 5 | 53448 | 34845 | 11632 | 58768 (254) | never | 515 | 0.202 |
| 1 | 6 | 58684 | 37441 | 11204 | 61068 (255) | never | 515 | 0.221 |
| 2 | 1 | 20 | 7811 | 20 | 81920 (254) | never | 515 | 0.000 |
| 2 | 2 | 47064 | 35714 | 10676 | 50744 (255) | never | 515 | 0.177 |
| 2 | 3 | 48288 | 34456 | 10252 | 52948 (254) | never | 515 | 0.182 |
| 2 | 4 | 54840 | 38135 | 12540 | 54840 (256) | never | 515 | 0.207 |
| 2 | 5 | 53448 | 34845 | 11632 | 58768 (254) | never | 515 | 0.202 |
| 2 | 6 | 60400 | 38411 | 11296 | 62036 (255) | never | 515 | 0.228 |
| 3 | 1 | 32416 | 25918 | 7788 | 35140 (254) | never | 515 | 0.122 |
| 3 | 2 | 49744 | 36467 | 11056 | 51320 (255) | never | 515 | 0.188 |
| 3 | 3 | 53716 | 37679 | 12836 | 55520 (254) | never | 515 | 0.203 |
| 3 | 4 | 56720 | 39230 | 13248 | 57688 (254) | never | 515 | 0.214 |
| 3 | 5 | 59108 | 39558 | 12668 | 61832 (254) | never | 515 | 0.223 |
| 3 | 6 | 58776 | 39715 | 13532 | 59228 (255) | never | 515 | 0.222 |
| 4 | 1 | 13780 | 11890 | 2580 | 24340 (254) | never | 515 | 0.052 |
| 4 | 2 | 47852 | 33646 | 10508 | 49280 (255) | never | 515 | 0.180 |
| 4 | 3 | 52608 | 37402 | 12232 | 53920 (255) | never | 515 | 0.198 |
| 4 | 4 | 56484 | 37763 | 12428 | 57364 (255) | never | 515 | 0.213 |
| 4 | 5 | 57900 | 37938 | 12084 | 60916 (254) | never | 515 | 0.218 |
| 4 | 6 | 58700 | 39328 | 13440 | 58700 (256) | never | 515 | 0.221 |
| 5 | 1 | 22924 | 18192 | 4684 | 26844 (254) | never | 515 | 0.086 |
| 5 | 2 | 45760 | 32129 | 10116 | 45804 (255) | never | 515 | 0.173 |
| 5 | 3 | 50576 | 35470 | 10920 | 52796 (254) | never | 515 | 0.191 |
| 5 | 4 | 56324 | 37173 | 12812 | 56428 (255) | never | 515 | 0.212 |
| 5 | 5 | 56456 | 38142 | 12644 | 59628 (254) | never | 515 | 0.213 |
| 5 | 6 | 59936 | 38911 | 12308 | 59936 (256) | never | 515 | 0.226 |
| 6 | 1 | 29364 | 23368 | 6716 | 34076 (254) | never | 515 | 0.111 |
| 6 | 2 | 43024 | 30498 | 9536 | 43268 (255) | never | 515 | 0.162 |
| 6 | 3 | 49512 | 34381 | 11472 | 51968 (254) | never | 515 | 0.187 |
| 6 | 4 | 54080 | 36276 | 12120 | 55240 (254) | never | 515 | 0.204 |
| 6 | 5 | 56100 | 37187 | 12052 | 58436 (254) | never | 515 | 0.212 |
| 6 | 6 | 58380 | 38162 | 12188 | 58380 (256) | never | 515 | 0.220 |

