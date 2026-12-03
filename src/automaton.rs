//! The interface shared by every automaton, plus starting patterns.

use crate::grid::Bounds;

/// How a cell should be drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CellShade {
    /// Off and free to turn on.
    Empty,
    /// On.
    Alive,
    /// Off and cooling down before it may turn on again. The value is the
    /// fraction of the cooldown still remaining, in `(0, 1]`.
    Cooling(f32),
}

/// A cellular automaton on the infinite integer plane.
pub trait Automaton: Send + Sync {
    /// A short human readable description, such as `"Advanced UW (wait 5, death 1)"`.
    fn name(&self) -> String;
    /// Advances the automaton by one generation.
    fn step(&mut self);
    /// The number of generations stepped so far.
    fn generation(&self) -> u64;
    /// The number of cells that are on.
    fn population(&self) -> usize;
    /// Whether the cell at `(x, y)` is on.
    fn is_alive(&self, x: i64, y: i64) -> bool;
    /// Turns the cell at `(x, y)` on or off, clearing any timers it had.
    fn set_alive(&mut self, x: i64, y: i64, alive: bool);
    /// How the cell at `(x, y)` should be drawn.
    fn shade(&self, x: i64, y: i64) -> CellShade;
    /// The smallest rectangle holding every cell that is not [`CellShade::Empty`],
    /// or `None` when every cell is empty.
    fn bounds(&self) -> Option<Bounds>;
    /// Turns every cell off and resets the generation counter.
    fn clear(&mut self);

    /// Advances the automaton by `steps` generations.
    fn iterate(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step();
        }
    }

    /// Toggles the cell at `(x, y)`.
    fn toggle(&mut self, x: i64, y: i64) {
        let alive = self.is_alive(x, y);
        self.set_alive(x, y, !alive);
    }

    /// Prints the non-empty area as text, one character per cell.
    fn show(&self) {
        let Some(b) = self.bounds() else {
            println!("(empty)");
            return;
        };
        for y in b.min_y..=b.max_y {
            let line: String = (b.min_x..=b.max_x)
                .map(|x| match self.shade(x, y) {
                    CellShade::Alive => '█',
                    CellShade::Cooling(_) => '·',
                    CellShade::Empty => ' ',
                })
                .collect();
            println!("{}", line.trim_end());
        }
    }
}

/// Named starting patterns, centred on the origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seed {
    /// A single cell.
    Dot,
    /// A plus sign of five cells. This was the original `cosmos` start.
    Plus,
    /// A Game of Life glider.
    Glider,
    /// The Game of Life R-pentomino.
    RPentomino,
    /// A random square soup.
    Random {
        size: u32,
        density: f64,
        rng_seed: u64,
    },
}

impl Seed {
    /// The cells that start on.
    pub fn cells(&self) -> Vec<(i64, i64)> {
        match *self {
            Seed::Dot => vec![(0, 0)],
            Seed::Plus => vec![(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)],
            Seed::Glider => vec![(0, -1), (1, 0), (-1, 1), (0, 1), (1, 1)],
            Seed::RPentomino => vec![(0, -1), (1, -1), (-1, 0), (0, 0), (0, 1)],
            Seed::Random {
                size,
                density,
                rng_seed,
            } => {
                let mut rng = SplitMix64(rng_seed);
                let half = size as i64 / 2;
                let mut cells = Vec::new();
                for y in -half..size as i64 - half {
                    for x in -half..size as i64 - half {
                        if rng.next_f64() < density {
                            cells.push((x, y));
                        }
                    }
                }
                cells
            }
        }
    }

    /// Turns this pattern's cells on in `automaton`.
    pub fn plant(&self, automaton: &mut dyn Automaton) {
        for (x, y) in self.cells() {
            automaton.set_alive(x, y, true);
        }
    }
}

/// A tiny deterministic random number generator, so seeds are reproducible
/// without pulling in a dependency.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}
