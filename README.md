# cosmos

`cosmos` is a cellular automata simulator with an interactive viewer, a GIF
exporter and a tool for measuring how patterns grow.

![The advanced Ulam-Warburton automaton with wait 3 and death 2](docs/images/advanced-uw-wait3-death2.gif)

Its main automaton is a version of the
[Ulam-Warburton automaton](https://en.wikipedia.org/wiki/Ulam%E2%80%93Warburton_automaton)
that I created. It has similar rules to the core Ulam-Warburton automaton, but
it also has a death timer that forces active cells to die and become inactive
after being on for a configurable duration. Once a cell is off, it must wait a
configurable duration before it can turn back on. This makes more interesting
patterns than the base Ulam-Warburton automaton.

`cosmos` can also run any automaton written as a rule string, such as Conway's
Game of Life, and every automaton lives on a grid that grows as the pattern
does, so nothing ever runs into a wall.

## To run

You need Rust 1.97.1 or newer (`rustup update stable`). On Linux, Bevy also
needs a few system libraries; on Debian or Ubuntu:

```sh
sudo apt install pkg-config libudev-dev libwayland-dev libxkbcommon-dev
```

Then:

```sh
cargo run --release
```

opens the viewer on the advanced Ulam-Warburton automaton with wait 5 and
death 1, starting from a plus sign, exactly like earlier versions did.

### Viewer controls

| Input | Action |
|---|---|
| Space | Pause or resume |
| N | Step one generation while paused |
| `-` / `=` | Slower / faster |
| Left click or drag | Draw cells (starting on an on cell erases instead) |
| Right click or drag | Erase cells |
| Mouse wheel | Zoom |
| Middle drag, arrow keys or WASD | Pan |
| R | Reset to the starting pattern |
| C | Clear every cell |
| G | Start recording a GIF; press again to save it as `cosmos-<time>.gif` |
| H | Hide or show the help text |

Cells that are on are blue. Cells that are cooling down before they may turn on
again fade from purple to the background.

### Choosing an automaton

Every command takes the same options:

```sh
# The advanced Ulam-Warburton automaton with other timers
cargo run --release -- view --wait 3 --death 2

# Any rule string, from a different starting pattern
cargo run --release -- view --rule B3/S23 --seed r-pentomino
cargo run --release -- view --rule B2/S/C3 --seed random --random-size 60
```

| Option | Meaning |
|---|---|
| `--wait N` | Generations a cell must stay off after dying (default 5) |
| `--death N` | Generations a cell stays on before it dies (default 1) |
| `--rule RULE` | Use a rule string instead of the advanced Ulam-Warburton automaton |
| `--seed KIND` | `dot`, `plus` (default), `glider`, `r-pentomino` or `random` |
| `--random-size N`, `--density F`, `--rng-seed N` | Shape of the `random` seed |
| `--speed-ms N` | Viewer only: milliseconds between generations |

#### Rule strings

A rule is written `B<digits>/S<digits>`, optionally followed by `/C<states>` and
a neighbourhood, `/M` for the 8 surrounding cells (the default) or `/V` for the
4 orthogonal ones.

* `B` lists the neighbour counts that turn an off cell on.
* `S` lists the neighbour counts that keep an on cell on.
* `/C<n>` makes it a "Generations" rule: a cell that stops being on spends
  `n - 2` generations cooling down before it can turn on again.

| Rule | Automaton |
|---|---|
| `B3/S23` | Conway's Game of Life |
| `B36/S23` | HighLife |
| `B2/S/C3` | Brian's Brain |
| `B1/S01234/V` | The classic Ulam-Warburton automaton |

### Exporting a GIF

```sh
cargo run --release -- gif --steps 120 --scale 2 -o uw.gif
cargo run --release -- gif --rule B3/S23 --seed r-pentomino --steps 300 --radius 60 -o life.gif
```

`--scale` sets pixels per cell, `--delay-ms` the time per frame, and `--radius`
draws a fixed square around the origin instead of the whole pattern.

### Measuring populations

```sh
cargo run --release -- characterize --max-wait 6 --max-death 6 --steps 256 --csv populations.csv
```

runs every wait/death combination and prints a summary table. See
[docs/characterization.md](docs/characterization.md) for what it shows.

### Using it as a library

The simulation has no dependency on the viewer:

```rust
use cosmos::{Automaton, Seed};
use cosmos::uw::AdvancedUlamWarburtonCA;

let mut ca = AdvancedUlamWarburtonCA::new(5, 1);
Seed::Plus.plant(&mut ca);
ca.iterate(50);
println!("{} cells on", ca.population());
ca.show();
```

Run the tests with `cargo test`.

## Gallery

| | |
|---|---|
| ![Wait 5, death 1](docs/images/advanced-uw-wait5-death1.gif) | ![Wait 0, death 1](docs/images/advanced-uw-wait0-death1.gif) |
| Advanced Ulam-Warburton, wait 5, death 1 (the default) | Wait 0, death 1: collapses to 20 cells at every power of two |
| ![Classic Ulam-Warburton](docs/images/classic-uw.gif) | ![Brian's Brain](docs/images/brians-brain.gif) |
| The classic Ulam-Warburton automaton, `B1/S01234/V` | Brian's Brain, `B2/S/C3`, from a random soup |
| ![Game of Life](docs/images/life-r-pentomino.gif) | ![Population chart](docs/images/population.png) |
| Game of Life, R-pentomino | Cells on per generation ([details](docs/characterization.md)) |

## TODO
- [x] Implement Advanced Ulam Warburton
- [x] Make Bevy preview
- [x] Make expandable 2D grid data structure
- [x] Make Bevy screen interactive
- [x] Create GIF exporter
- [x] Characterize the number of on cells for each type of the advanced UW automaton
- [x] Add generic rule input version of CA
- [x] Add documentation and pretty pictures
