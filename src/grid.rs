//! An expandable 2D grid.
//!
//! [`ExpandableGrid`] stores cells in a dense [`ndarray::Array2`] but addresses
//! them with signed `(x, y)` coordinates. Reading outside the allocated area
//! returns the default cell; writing outside it grows the allocation, so an
//! automaton built on top of it behaves as if it lived on an infinite plane.

use ndarray::{Array2, s};

/// An axis-aligned rectangle of cells, inclusive on both ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub min_x: i64,
    pub min_y: i64,
    pub max_x: i64,
    pub max_y: i64,
}

impl Bounds {
    /// A rectangle holding the single cell `(x, y)`.
    pub fn point(x: i64, y: i64) -> Self {
        Self {
            min_x: x,
            min_y: y,
            max_x: x,
            max_y: y,
        }
    }

    pub fn width(&self) -> usize {
        (self.max_x - self.min_x + 1) as usize
    }

    pub fn height(&self) -> usize {
        (self.max_y - self.min_y + 1) as usize
    }

    pub fn contains(&self, x: i64, y: i64) -> bool {
        x >= self.min_x && x <= self.max_x && y >= self.min_y && y <= self.max_y
    }

    /// The smallest rectangle containing both `self` and `(x, y)`.
    pub fn include(&mut self, x: i64, y: i64) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    /// The smallest rectangle containing both rectangles.
    pub fn union(&self, other: &Bounds) -> Bounds {
        Bounds {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    /// This rectangle grown by `margin` cells on every side.
    pub fn expand(&self, margin: i64) -> Bounds {
        Bounds {
            min_x: self.min_x - margin,
            min_y: self.min_y - margin,
            max_x: self.max_x + margin,
            max_y: self.max_y + margin,
        }
    }
}

/// Grows `bounds` to include `(x, y)`, starting from nothing when it is `None`.
pub fn include(bounds: &mut Option<Bounds>, x: i64, y: i64) {
    match bounds {
        Some(b) => b.include(x, y),
        None => *bounds = Some(Bounds::point(x, y)),
    }
}

/// A 2D grid on the whole integer plane that allocates storage as it is written to.
#[derive(Clone, Debug)]
pub struct ExpandableGrid<T> {
    data: Array2<T>,
    min_x: i64,
    min_y: i64,
    default: T,
}

impl<T: Clone + Default> Default for ExpandableGrid<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + Default> ExpandableGrid<T> {
    /// An empty grid. Nothing is allocated until a cell is written.
    pub fn new() -> Self {
        Self {
            data: Array2::default((0, 0)),
            min_x: 0,
            min_y: 0,
            default: T::default(),
        }
    }

    /// A grid with storage already allocated for `bounds`.
    pub fn with_bounds(bounds: Bounds) -> Self {
        let mut grid = Self::new();
        grid.reserve(bounds);
        grid
    }

    /// The allocated area, or `None` if nothing has been allocated yet.
    pub fn allocated(&self) -> Option<Bounds> {
        let (rows, cols) = self.data.dim();
        if rows == 0 || cols == 0 {
            return None;
        }
        Some(Bounds {
            min_x: self.min_x,
            min_y: self.min_y,
            max_x: self.min_x + cols as i64 - 1,
            max_y: self.min_y + rows as i64 - 1,
        })
    }

    fn index(&self, x: i64, y: i64) -> Option<(usize, usize)> {
        let (rows, cols) = self.data.dim();
        let col = x - self.min_x;
        let row = y - self.min_y;
        if col >= 0 && row >= 0 && (col as usize) < cols && (row as usize) < rows {
            Some((row as usize, col as usize))
        } else {
            None
        }
    }

    /// The cell at `(x, y)`, or the default cell if that area was never written.
    pub fn get(&self, x: i64, y: i64) -> &T {
        match self.index(x, y) {
            Some((r, c)) => &self.data[[r, c]],
            None => &self.default,
        }
    }

    /// A mutable reference to the cell at `(x, y)`, growing the grid if needed.
    pub fn get_mut(&mut self, x: i64, y: i64) -> &mut T {
        self.reserve(Bounds::point(x, y));
        let (r, c) = self.index(x, y).expect("reserve allocates the cell");
        &mut self.data[[r, c]]
    }

    pub fn set(&mut self, x: i64, y: i64, value: T) {
        *self.get_mut(x, y) = value;
    }

    /// Makes sure every cell in `bounds` is allocated.
    ///
    /// When the grid has to grow, it grows by at least half of its current size
    /// on the side that needs it, so repeated growth is amortised.
    pub fn reserve(&mut self, bounds: Bounds) {
        let current = match self.allocated() {
            Some(current) => current,
            None => {
                self.data = Array2::from_elem((bounds.height(), bounds.width()), T::default());
                self.min_x = bounds.min_x;
                self.min_y = bounds.min_y;
                return;
            }
        };
        if current.contains(bounds.min_x, bounds.min_y)
            && current.contains(bounds.max_x, bounds.max_y)
        {
            return;
        }

        let grow_x = (current.width() as i64 / 2).max(8);
        let grow_y = (current.height() as i64 / 2).max(8);
        let mut next = current;
        if bounds.min_x < current.min_x {
            next.min_x = bounds.min_x.min(current.min_x - grow_x);
        }
        if bounds.max_x > current.max_x {
            next.max_x = bounds.max_x.max(current.max_x + grow_x);
        }
        if bounds.min_y < current.min_y {
            next.min_y = bounds.min_y.min(current.min_y - grow_y);
        }
        if bounds.max_y > current.max_y {
            next.max_y = bounds.max_y.max(current.max_y + grow_y);
        }

        let mut data = Array2::from_elem((next.height(), next.width()), T::default());
        let row0 = (current.min_y - next.min_y) as usize;
        let col0 = (current.min_x - next.min_x) as usize;
        data.slice_mut(s![
            row0..row0 + current.height(),
            col0..col0 + current.width()
        ])
        .assign(&self.data);
        self.data = data;
        self.min_x = next.min_x;
        self.min_y = next.min_y;
    }

    /// Resets every cell to the default without releasing storage.
    pub fn clear(&mut self) {
        self.data.fill(T::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_outside_return_default() {
        let grid: ExpandableGrid<u8> = ExpandableGrid::new();
        assert_eq!(*grid.get(-100, 42), 0);
        assert!(grid.allocated().is_none());
    }

    #[test]
    fn writes_grow_and_keep_existing_values() {
        let mut grid: ExpandableGrid<u8> = ExpandableGrid::new();
        grid.set(0, 0, 1);
        grid.set(-50, 3, 2);
        grid.set(70, -20, 3);
        grid.set(5, 500, 4);
        assert_eq!(*grid.get(0, 0), 1);
        assert_eq!(*grid.get(-50, 3), 2);
        assert_eq!(*grid.get(70, -20), 3);
        assert_eq!(*grid.get(5, 500), 4);
        assert_eq!(*grid.get(1, 1), 0);
        let alloc = grid.allocated().unwrap();
        assert!(alloc.contains(-50, -20) && alloc.contains(70, 500));
    }

    #[test]
    fn bounds_helpers() {
        let mut b = Bounds::point(1, 2);
        b.include(-3, 5);
        assert_eq!(
            b,
            Bounds {
                min_x: -3,
                min_y: 2,
                max_x: 1,
                max_y: 5
            }
        );
        assert_eq!(b.width(), 5);
        assert_eq!(b.height(), 4);
        assert_eq!(b.expand(1).width(), 7);
    }
}
