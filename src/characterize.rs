//! Measures how many cells are on, generation by generation, for every
//! combination of wait and death times of the advanced Ulam-Warburton automaton.

use std::fmt::Write as _;
use std::io::Write;

use crate::automaton::{Automaton, Seed};
use crate::uw::AdvancedUlamWarburtonCA;

/// The population history of one wait/death combination.
#[derive(Clone, Debug)]
pub struct Series {
    pub wait_time: usize,
    pub death_time: usize,
    /// Cells on at each generation, starting with the seed at generation 0.
    pub population: Vec<usize>,
    /// Width of the pattern's bounding box at the last generation (0 if it died out).
    pub final_width: usize,
}

impl Series {
    pub fn final_population(&self) -> usize {
        *self.population.last().unwrap_or(&0)
    }

    /// The largest population and the first generation it was reached.
    pub fn peak(&self) -> (usize, usize) {
        let mut best = (0, 0);
        for (generation, &p) in self.population.iter().enumerate() {
            if p > best.0 {
                best = (p, generation);
            }
        }
        best
    }

    /// The first generation with no cells on, if any.
    pub fn extinct_at(&self) -> Option<usize> {
        self.population.iter().position(|&p| p == 0)
    }

    /// The fraction of the final bounding box that is on.
    pub fn final_density(&self) -> f64 {
        if self.final_width == 0 {
            0.0
        } else {
            self.final_population() as f64 / (self.final_width * self.final_width) as f64
        }
    }

    /// The mean population over the last `window` generations. Some
    /// combinations swing wildly from one generation to the next, so this is a
    /// steadier measure of size than the final population.
    pub fn tail_mean(&self, window: usize) -> f64 {
        let tail = &self.population[self.population.len().saturating_sub(window.max(1))..];
        tail.iter().sum::<usize>() as f64 / tail.len() as f64
    }

    /// The smallest population in the second half of the run. A tiny value
    /// compared to [`Series::tail_mean`] means the pattern keeps collapsing and regrowing.
    pub fn late_minimum(&self) -> usize {
        let n = self.population.len();
        self.population[n / 2..].iter().copied().min().unwrap_or(0)
    }
}

/// Runs one combination for `steps` generations from `seed`.
pub fn run(wait_time: usize, death_time: usize, steps: usize, seed: Seed) -> Series {
    let mut ca = AdvancedUlamWarburtonCA::new(wait_time, death_time);
    seed.plant(&mut ca);
    let mut population = Vec::with_capacity(steps + 1);
    population.push(ca.population());
    for _ in 0..steps {
        ca.step();
        population.push(ca.population());
    }
    let final_width = ca.bounds().map_or(0, |b| b.width().max(b.height()));
    Series {
        wait_time,
        death_time,
        population,
        final_width,
    }
}

/// Runs every combination of wait times and death times.
pub fn sweep(
    wait_times: impl IntoIterator<Item = usize>,
    death_times: impl IntoIterator<Item = usize> + Clone,
    steps: usize,
    seed: Seed,
) -> Vec<Series> {
    let mut all = Vec::new();
    for wait in wait_times {
        for death in death_times.clone() {
            all.push(run(wait, death, steps, seed));
        }
    }
    all
}

/// Writes the full history as CSV with columns `wait_time,death_time,generation,population`.
pub fn write_csv(series: &[Series], mut out: impl Write) -> std::io::Result<()> {
    writeln!(out, "wait_time,death_time,generation,population")?;
    for s in series {
        for (generation, p) in s.population.iter().enumerate() {
            writeln!(out, "{},{},{},{}", s.wait_time, s.death_time, generation, p)?;
        }
    }
    Ok(())
}

/// A Markdown table summarising each combination.
pub fn summary_table(series: &[Series]) -> String {
    let mut table = String::new();
    table.push_str("| wait | death | final on | mean on, last 64 | late minimum | peak on (gen) | died out at | final width | final density |\n");
    table.push_str("|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    for s in series {
        let (peak, peak_gen) = s.peak();
        let _ = writeln!(
            table,
            "| {} | {} | {} | {:.0} | {} | {} ({}) | {} | {} | {:.3} |",
            s.wait_time,
            s.death_time,
            s.final_population(),
            s.tail_mean(64),
            s.late_minimum(),
            peak,
            peak_gen,
            s.extinct_at()
                .map_or("never".to_string(), |g| g.to_string()),
            s.final_width,
            s.final_density(),
        );
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_covers_every_combination() {
        let series = sweep(0..3, 1..3, 20, Seed::Plus);
        assert_eq!(series.len(), 6);
        assert!(
            series
                .iter()
                .all(|s| s.population.len() == 21 && s.population[0] == 5)
        );
        let table = summary_table(&series);
        assert_eq!(table.lines().count(), 2 + 6);
        let mut csv = Vec::new();
        write_csv(&series, &mut csv).unwrap();
        assert_eq!(String::from_utf8(csv).unwrap().lines().count(), 1 + 6 * 21);
    }

    #[test]
    fn tail_statistics() {
        let s = Series {
            wait_time: 0,
            death_time: 1,
            population: vec![5, 10, 1, 20, 30],
            final_width: 3,
        };
        assert_eq!(s.tail_mean(2), 25.0);
        assert_eq!(s.tail_mean(100), 13.2);
        assert_eq!(s.late_minimum(), 1);
        assert_eq!(s.peak(), (30, 4));
        assert_eq!(s.extinct_at(), None);
    }
}
