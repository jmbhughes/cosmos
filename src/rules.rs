//! Automata defined by a rule string.
//!
//! A rule is written `B<digits>/S<digits>`, optionally followed by
//! `/C<states>` and a neighbourhood letter, `/M` (Moore, the default) or `/V`
//! (von Neumann). For example:
//!
//! * `B3/S23` is Conway's Game of Life.
//! * `B36/S23` is HighLife.
//! * `B1/S01234/V` is the classic Ulam-Warburton automaton.
//! * `B2/S/C3` is Brian's Brain.
//!
//! `B` lists the neighbour counts that turn an off cell on, and `S` the counts
//! that keep an on cell on. With `/C<n>` (n ≥ 3) the rule follows the
//! "Generations" family: a cell that fails to survive spends `n - 2`
//! generations cooling down before it can be born again.

use std::fmt;
use std::str::FromStr;

use crate::automaton::{Automaton, CellShade};
use crate::grid::{Bounds, ExpandableGrid, include};

/// Which cells count as neighbours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neighborhood {
    /// The eight surrounding cells.
    Moore,
    /// The four orthogonally adjacent cells.
    VonNeumann,
}

impl Neighborhood {
    fn offsets(&self) -> &'static [(i64, i64)] {
        match self {
            Neighborhood::Moore => &[
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, 0),
                (1, 0),
                (-1, 1),
                (0, 1),
                (1, 1),
            ],
            Neighborhood::VonNeumann => &[(0, -1), (-1, 0), (1, 0), (0, 1)],
        }
    }

    fn max_neighbors(&self) -> u8 {
        self.offsets().len() as u8
    }
}

/// A parsed rule string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    birth: [bool; 9],
    survive: [bool; 9],
    states: u8,
    neighborhood: Neighborhood,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleParseError(String);

impl fmt::Display for RuleParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid rule: {}", self.0)
    }
}

impl std::error::Error for RuleParseError {}

impl FromStr for Rule {
    type Err = RuleParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let err = |msg: &str| RuleParseError(format!("{msg} in {text:?}"));
        let mut birth = None;
        let mut survive = None;
        let mut states = 2u8;
        let mut neighborhood = Neighborhood::Moore;

        let digits = |part: &str| -> Result<[bool; 9], RuleParseError> {
            let mut set = [false; 9];
            for ch in part.chars() {
                let d = ch
                    .to_digit(10)
                    .filter(|d| *d <= 8)
                    .ok_or_else(|| err("expected digits 0-8"))?;
                set[d as usize] = true;
            }
            Ok(set)
        };

        for part in text.trim().split('/') {
            let mut chars = part.chars();
            let Some(tag) = chars.next() else {
                return Err(err("empty section"));
            };
            let rest = chars.as_str();
            match tag.to_ascii_uppercase() {
                'B' => birth = Some(digits(rest)?),
                'S' => survive = Some(digits(rest)?),
                'C' | 'G' => {
                    states = rest
                        .parse()
                        .map_err(|_| err("expected a number of states after C"))?;
                    if states < 2 {
                        return Err(err("a rule needs at least 2 states"));
                    }
                }
                'M' if rest.is_empty() => neighborhood = Neighborhood::Moore,
                'V' if rest.is_empty() => neighborhood = Neighborhood::VonNeumann,
                _ => return Err(err(&format!("unknown section {part:?}"))),
            }
        }

        let birth = birth.ok_or_else(|| err("missing B section"))?;
        let survive = survive.ok_or_else(|| err("missing S section"))?;
        if birth[0] {
            return Err(err("B0 would turn on the whole infinite plane"));
        }
        let max = neighborhood.max_neighbors() as usize;
        if birth[max + 1..]
            .iter()
            .chain(&survive[max + 1..])
            .any(|b| *b)
        {
            return Err(err(&format!(
                "this neighbourhood only has {max} neighbours"
            )));
        }
        Ok(Rule {
            birth,
            survive,
            states,
            neighborhood,
        })
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = |set: &[bool; 9]| -> String {
            (0..9)
                .filter(|d| set[*d])
                .map(|d| char::from(b'0' + d as u8))
                .collect()
        };
        write!(f, "B{}/S{}", list(&self.birth), list(&self.survive))?;
        if self.states > 2 {
            write!(f, "/C{}", self.states)?;
        }
        if self.neighborhood == Neighborhood::VonNeumann {
            write!(f, "/V")?;
        }
        Ok(())
    }
}

/// A cellular automaton that follows any [`Rule`].
///
/// Cell state 0 is off, 1 is on, and 2 and above are cooling down.
#[derive(Clone, Debug)]
pub struct RuleCA {
    rule: Rule,
    cells: ExpandableGrid<u8>,
    active: Option<Bounds>,
    generation: u64,
    population: usize,
    next: Vec<u8>,
}

impl RuleCA {
    pub fn new(rule: Rule) -> Self {
        Self {
            rule,
            cells: ExpandableGrid::new(),
            active: None,
            generation: 0,
            population: 0,
            next: Vec::new(),
        }
    }

    pub fn rule(&self) -> &Rule {
        &self.rule
    }
}

impl Automaton for RuleCA {
    fn name(&self) -> String {
        format!("Rule {}", self.rule)
    }

    fn step(&mut self) {
        self.generation += 1;
        let Some(active) = self.active else { return };
        let region = active.expand(1);
        self.cells.reserve(region);

        let (w, h) = (region.width(), region.height());
        let offsets = self.rule.neighborhood.offsets();
        self.next.clear();
        self.next.resize(w * h, 0);
        let mut next_active = None;
        let mut population = 0;
        for y in region.min_y..=region.max_y {
            for x in region.min_x..=region.max_x {
                let state = *self.cells.get(x, y);
                let count = offsets
                    .iter()
                    .filter(|(dx, dy)| *self.cells.get(x + dx, y + dy) == 1)
                    .count();
                let next = match state {
                    0 if self.rule.birth[count] => 1,
                    0 => 0,
                    1 if self.rule.survive[count] => 1,
                    s if s + 1 < self.rule.states => s + 1,
                    _ => 0,
                };
                self.next[(y - region.min_y) as usize * w + (x - region.min_x) as usize] = next;
                if next != 0 {
                    include(&mut next_active, x, y);
                }
                population += (next == 1) as usize;
            }
        }
        for y in region.min_y..=region.max_y {
            for x in region.min_x..=region.max_x {
                self.cells.set(
                    x,
                    y,
                    self.next[(y - region.min_y) as usize * w + (x - region.min_x) as usize],
                );
            }
        }
        debug_assert_eq!(h * w, self.next.len());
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
        *self.cells.get(x, y) == 1
    }

    fn set_alive(&mut self, x: i64, y: i64, alive: bool) {
        let was_alive = self.is_alive(x, y);
        self.cells.set(x, y, alive as u8);
        match (was_alive, alive) {
            (false, true) => self.population += 1,
            (true, false) => self.population -= 1,
            _ => {}
        }
        if alive {
            include(&mut self.active, x, y);
        }
    }

    fn shade(&self, x: i64, y: i64) -> CellShade {
        match *self.cells.get(x, y) {
            0 => CellShade::Empty,
            1 => CellShade::Alive,
            s => CellShade::Cooling((self.rule.states - s) as f32 / (self.rule.states - 2) as f32),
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

    fn ca(rule: &str) -> RuleCA {
        RuleCA::new(rule.parse().unwrap())
    }

    #[test]
    fn parses_and_prints_rules() {
        for text in ["B3/S23", "B36/S23", "B1/S01234/V", "B2/S/C3"] {
            assert_eq!(text.parse::<Rule>().unwrap().to_string(), text);
        }
        assert_eq!("b3/s23/m".parse::<Rule>().unwrap().to_string(), "B3/S23");
        assert!("B0/S".parse::<Rule>().is_err());
        assert!("B3".parse::<Rule>().is_err());
        assert!("B5/S/V".parse::<Rule>().is_err());
        assert!("B9/S".parse::<Rule>().is_err());
        assert!("B3/S23/X".parse::<Rule>().is_err());
    }

    #[test]
    fn classic_ulam_warburton_matches_oeis() {
        // OEIS A147562: cells on after n generations of the Ulam-Warburton automaton.
        let expected = [
            1, 5, 9, 21, 25, 37, 49, 85, 89, 101, 113, 149, 161, 197, 233, 341, 345, 357, 369,
        ];
        let mut uw = ca("B1/S01234/V");
        Seed::Dot.plant(&mut uw);
        for (n, want) in expected.iter().enumerate() {
            assert_eq!(uw.population(), *want, "generation {n}");
            uw.step();
        }
    }

    #[test]
    fn glider_moves_diagonally() {
        let mut life = ca("B3/S23");
        Seed::Glider.plant(&mut life);
        let before: Vec<_> = Seed::Glider.cells();
        life.iterate(4);
        assert_eq!(life.population(), 5);
        for (x, y) in before {
            assert!(life.is_alive(x + 1, y + 1));
        }
    }

    #[test]
    fn blinker_oscillates() {
        let mut life = ca("B3/S23");
        for x in -1..=1 {
            life.set_alive(x, 0, true);
        }
        life.step();
        assert!((-1..=1).all(|y| life.is_alive(0, y)));
        assert!(!life.is_alive(-1, 0));
        life.step();
        assert!((-1..=1).all(|x| life.is_alive(x, 0)));
    }

    #[test]
    fn generations_rules_cool_down() {
        let mut brain = ca("B2/S/C3");
        brain.set_alive(0, 0, true);
        brain.set_alive(1, 0, true);
        brain.step();
        assert!(matches!(brain.shade(0, 0), CellShade::Cooling(_)));
        brain.step();
        assert_eq!(brain.shade(0, 0), CellShade::Empty);
    }
}
