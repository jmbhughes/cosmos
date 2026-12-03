//! The advanced Ulam-Warburton automaton.
//!
//! The rules follow the Ulam-Warburton automaton: an off cell with exactly one
//! on neighbour in its von Neumann neighbourhood turns on. On top of that, a
//! cell that has been on for more than `death_time` generations turns off, and
//! an off cell must then wait `wait_time` generations before it can turn on again.

use crate::automaton::{Automaton, CellShade};
use crate::grid::{Bounds, ExpandableGrid, include};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct UwCell {
    on: bool,
    /// Generations this cell has been on.
    age: usize,
    /// Generations left before this cell may turn on again.
    wait: usize,
}

impl UwCell {
    fn is_quiescent(&self) -> bool {
        !self.on && self.age == 0 && self.wait == 0
    }
}

/// The Ulam-Warburton automaton with a death timer and a cooldown.
#[derive(Clone, Debug)]
pub struct AdvancedUlamWarburtonCA {
    cells: ExpandableGrid<UwCell>,
    /// Bounds of every cell that is not quiescent.
    active: Option<Bounds>,
    wait_time: usize,
    death_time: usize,
    generation: u64,
    population: usize,
    counts: Vec<u8>,
}

impl AdvancedUlamWarburtonCA {
    /// A new, empty automaton on an unbounded plane.
    ///
    /// `wait_time` is how many generations a cell must stay off after dying, and
    /// `death_time` is how many generations a cell may stay on before it dies.
    pub fn new(wait_time: usize, death_time: usize) -> Self {
        Self {
            cells: ExpandableGrid::new(),
            active: None,
            wait_time,
            death_time,
            generation: 0,
            population: 0,
            counts: Vec::new(),
        }
    }

    pub fn wait_time(&self) -> usize {
        self.wait_time
    }

    pub fn death_time(&self) -> usize {
        self.death_time
    }
}

impl Automaton for AdvancedUlamWarburtonCA {
    fn name(&self) -> String {
        format!(
            "Advanced Ulam-Warburton (wait {}, death {})",
            self.wait_time, self.death_time
        )
    }

    fn step(&mut self) {
        self.generation += 1;
        let Some(active) = self.active else { return };
        let region = active.expand(1);
        self.cells.reserve(region.expand(1));

        // Count on neighbours from the previous generation before changing anything.
        let (w, h) = (region.width(), region.height());
        self.counts.clear();
        self.counts.resize(w * h, 0);
        for y in region.min_y..=region.max_y {
            for x in region.min_x..=region.max_x {
                let on = |dx: i64, dy: i64| self.cells.get(x + dx, y + dy).on as u8;
                let i = (y - region.min_y) as usize * w + (x - region.min_x) as usize;
                self.counts[i] = on(1, 0) + on(-1, 0) + on(0, 1) + on(0, -1);
            }
        }

        let mut next_active = None;
        let mut population = 0;
        for y in region.min_y..=region.max_y {
            for x in region.min_x..=region.max_x {
                let grow =
                    self.counts[(y - region.min_y) as usize * w + (x - region.min_x) as usize] == 1;
                let cell = self.cells.get_mut(x, y);
                if cell.is_quiescent() && !grow {
                    continue;
                }
                if cell.on {
                    cell.age += 1;
                } else if cell.wait >= 1 {
                    cell.wait -= 1;
                }
                if grow && cell.wait == 0 {
                    cell.on = true;
                    cell.age = 1;
                }
                if cell.age > self.death_time {
                    cell.age = 0;
                    cell.wait = self.wait_time;
                    cell.on = false;
                }
                if cell.on {
                    population += 1;
                }
                if !cell.is_quiescent() {
                    include(&mut next_active, x, y);
                }
            }
        }
        self.active = next_active;
        self.population = population;
    }

    fn generation(&self) -> u64 {
        self.generation
    }

    fn population(&self) -> usize {
        self.population
    }

    fn is_alive(&self, x: i64, y: i64) -> bool {
        self.cells.get(x, y).on
    }

    fn set_alive(&mut self, x: i64, y: i64, alive: bool) {
        let cell = self.cells.get_mut(x, y);
        if cell.on != alive {
            if alive {
                self.population += 1;
            } else {
                self.population -= 1;
            }
        }
        *cell = UwCell {
            on: alive,
            age: 0,
            wait: 0,
        };
        if alive {
            include(&mut self.active, x, y);
        }
    }

    fn shade(&self, x: i64, y: i64) -> CellShade {
        let cell = self.cells.get(x, y);
        if cell.on {
            CellShade::Alive
        } else if cell.wait > 0 && self.wait_time > 0 {
            CellShade::Cooling(cell.wait as f32 / self.wait_time as f32)
        } else {
            CellShade::Empty
        }
    }

    fn bounds(&self) -> Option<Bounds> {
        self.active
    }

    fn clear(&mut self) {
        self.cells.clear();
        self.active = None;
        self.population = 0;
        self.generation = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automaton::Seed;

    /// A direct port of the original fixed-grid implementation, used to check
    /// that the rewrite produces the same patterns.
    struct Original {
        n: usize,
        grid: Vec<u8>,
        age: Vec<usize>,
        waiting_age: Vec<usize>,
        death_time: usize,
        wait_time: usize,
    }

    impl Original {
        fn new(n: usize, wait_time: usize, death_time: usize) -> Self {
            Self {
                n,
                grid: vec![0; n * n],
                age: vec![0; n * n],
                waiting_age: vec![1; n * n],
                death_time,
                wait_time,
            }
        }

        fn step(&mut self) {
            let n = self.n as i64;
            let at = |g: &Vec<u8>, i: i64, j: i64| {
                if i < 0 || j < 0 || i >= n || j >= n {
                    0
                } else {
                    g[(i * n + j) as usize]
                }
            };
            let mut mask = vec![false; self.grid.len()];
            for i in 0..n {
                for j in 0..n {
                    let c = at(&self.grid, i - 1, j)
                        + at(&self.grid, i + 1, j)
                        + at(&self.grid, i, j - 1)
                        + at(&self.grid, i, j + 1);
                    mask[(i * n + j) as usize] = c == 1;
                }
            }
            for k in 0..self.grid.len() {
                if self.grid[k] == 1 {
                    self.age[k] += 1;
                } else if self.waiting_age[k] >= 1 {
                    self.waiting_age[k] -= 1;
                }
                if mask[k] && self.waiting_age[k] == 0 {
                    self.grid[k] = 1;
                    self.age[k] = 1;
                }
                if self.age[k] > self.death_time {
                    self.age[k] = 0;
                    self.waiting_age[k] = self.wait_time;
                    self.grid[k] = 0;
                }
            }
        }
    }

    #[test]
    fn matches_original_implementation() {
        for (wait, death) in [(5, 1), (0, 1), (2, 3), (1, 0), (4, 2)] {
            let n = 121usize;
            let c = (n / 2) as i64;
            let mut original = Original::new(n, wait, death);
            let mut ca = AdvancedUlamWarburtonCA::new(wait, death);
            for (x, y) in Seed::Plus.cells() {
                original.grid[((c + y) * n as i64 + c + x) as usize] = 1;
                ca.set_alive(x, y, true);
            }
            // Stay well inside the original's walls so the edges don't matter.
            for step in 0..50 {
                original.step();
                ca.step();
                for i in 0..n as i64 {
                    for j in 0..n as i64 {
                        assert_eq!(
                            original.grid[(i * n as i64 + j) as usize] == 1,
                            ca.is_alive(j - c, i - c),
                            "wait {wait}, death {death}, step {step}, cell ({j}, {i})"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn grows_past_the_old_wall() {
        let mut ca = AdvancedUlamWarburtonCA::new(5, 1);
        Seed::Plus.plant(&mut ca);
        ca.iterate(300);
        let b = ca.bounds().unwrap();
        assert!(b.width() > 200 && b.height() > 200, "{b:?}");
    }

    #[test]
    fn population_matches_a_recount() {
        let mut ca = AdvancedUlamWarburtonCA::new(3, 2);
        Seed::Plus.plant(&mut ca);
        ca.iterate(40);
        let b = ca.bounds().unwrap();
        let mut count = 0;
        for y in b.min_y..=b.max_y {
            for x in b.min_x..=b.max_x {
                count += ca.is_alive(x, y) as usize;
            }
        }
        assert_eq!(count, ca.population());
    }
}
