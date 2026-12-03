//! `cosmos` is a cellular automata simulator.
//!
//! * [`uw::AdvancedUlamWarburtonCA`] is the Ulam-Warburton automaton with a
//!   death timer and a cooldown.
//! * [`rules::RuleCA`] runs any rule written as a rule string such as `B3/S23`.
//! * Both live on an [`grid::ExpandableGrid`], so patterns never hit a wall.
//! * [`gif_export`] writes animated GIFs, and [`characterize`] sweeps the
//!   advanced Ulam-Warburton parameters.
//!
//! ```
//! use cosmos::{Automaton, Seed};
//! use cosmos::uw::AdvancedUlamWarburtonCA;
//!
//! let mut ca = AdvancedUlamWarburtonCA::new(5, 1);
//! Seed::Plus.plant(&mut ca);
//! ca.iterate(50);
//! assert!(ca.population() > 0);
//! ```

pub mod automaton;
pub mod characterize;
pub mod gif_export;
pub mod grid;
pub mod rules;
pub mod uw;

pub use automaton::{Automaton, CellShade, Seed};
