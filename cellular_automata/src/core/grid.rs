use super::{cell::Cell, error::Error, rule::Rule};
use crate::core::rule::Step;
use crate::parser::Pattern;
use std::fmt::{Display, Formatter, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeMode {
    Dead,
    Wrap,
}

#[derive(Clone, PartialEq)]
pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
    cells: Vec<C>,
}

impl<C: Cell> Display for Grid<C> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            if y > 0 {
                f.write_char('\n')?;
            }
            for x in 0..self.width {
                f.write_char(self.cells[self.index(x, y)].to_char())?;
            }
        }
        Ok(())
    }
}

impl<C: Cell> Grid<C> {
    fn bound_check(&self, x: usize, y: usize) -> Result<(), Error> {
        if x >= self.width || y >= self.height {
            return Err(Error::OutOfBounds);
        };
        Ok(())
    }
    fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
    pub fn new(width: usize, height: usize, edge_mode: EdgeMode) -> Result<Self, Error> {
        if height == 0 || width == 0 {
            return Err(Error::InvalidDimensions { width, height });
        }
        Ok(Grid::<C> {
            width,
            height,
            edge_mode,
            cells: vec![C::default(); width * height],
        })
    }
    pub fn from_pattern(pattern: Pattern<C>, edge_mode: EdgeMode) -> Result<Self, Error> {
        Self::from_cells(pattern.width, pattern.height, edge_mode, pattern.cells)
    }
    fn from_cells(
        width: usize,
        height: usize,
        edge_mode: EdgeMode,
        cells: Vec<C>,
    ) -> Result<Self, Error> {
        if width == 0 || height == 0 {
            return Err(Error::InvalidDimensions { width, height });
        }
        let expected = width
            .checked_mul(height)
            .ok_or(Error::InvalidDimensions { width, height })?;
        if cells.len() != expected {
            return Err(Error::CellCountMismatch {
                expected,
                got: cells.len(),
            });
        }
        Ok(Grid {
            width,
            height,
            edge_mode,
            cells,
        })
    }
    /// A grid of the given size, with every cell set by `C::random()`.
    pub fn random(width: usize, height: usize, edge_mode: EdgeMode) -> Result<Self, Error> {
        let count = width
            .checked_mul(height)
            .ok_or(Error::InvalidDimensions { width, height })?;
        let cells = (0..count).map(|_| C::random()).collect();
        Self::from_cells(width, height, edge_mode, cells)
    }
    fn paste(&mut self, other: &Grid<C>, x: usize, y: usize) -> Result<(), Error> {
        let fits = x
            .checked_add(other.width)
            .is_some_and(|end| end <= self.width)
            && y.checked_add(other.height)
                .is_some_and(|end| end <= self.height);
        if !fits {
            return Err(Error::PatternDoesNotFit {
                x,
                y,
                pattern_width: other.width,
                pattern_height: other.height,
                width: self.width,
                height: self.height,
            });
        }

        for (dy, row) in (y..y + other.height).enumerate() {
            for (dx, column) in (x..x + other.width).enumerate() {
                self.write(column, row, other.get(dx, dy)?.clone())?;
            }
        }

        Ok(())
    }
    pub fn paste_centered(&mut self, other: &Grid<C>) -> Result<(), Error> {
        let x = self.width.saturating_sub(other.width) / 2;
        let y = self.height.saturating_sub(other.height) / 2;
        self.paste(other, x, y)
    }
    /// The number of cells that are not in the default ("empty") state.
    pub fn live_cells(&self) -> usize {
        let empty = C::default();
        self.cells.iter().filter(|&cell| cell != &empty).count()
    }
    pub fn get(&self, x: usize, y: usize) -> Result<&C, Error> {
        self.bound_check(x, y)?;
        match self.cells.get(self.index(x, y)) {
            Option::Some(c) => Ok(c),
            Option::None => Err(Error::OutOfBounds),
        }
    }
    pub fn write(&mut self, x: usize, y: usize, cell: C) -> Result<(), Error> {
        self.bound_check(x, y)?;
        let i = self.index(x, y);
        self.cells[i] = cell;
        Ok(())
    }

    fn resolve(&self, x: usize, y: usize, dx: isize, dy: isize) -> Option<(usize, usize)> {
        match self.edge_mode {
            EdgeMode::Dead => {
                let nx = usize::try_from(x as isize + dx).ok()?; // returns None on Err
                let ny = usize::try_from(y as isize + dy).ok()?;
                if nx < self.width && ny < self.height {
                    Some((nx, ny))
                } else {
                    None
                }
            }
            EdgeMode::Wrap => {
                let nx = (x as isize + dx).rem_euclid(self.width as isize) as usize; // -1 % 5 gives -1 when operator % is used
                let ny = (y as isize + dy).rem_euclid(self.height as isize) as usize;
                Some((nx, ny))
            }
        }
    }

    /// The states of the neighbours of cell `(x, y)`, in the order of `offsets`.
    /// The result always has one entry per offset, so a neighbour outside the grid
    /// (in `Dead` mode) is `C::default()` and does not shift the other entries.
    fn neighbors_of(&self, x: usize, y: usize, offsets: &[(isize, isize)]) -> Vec<C> {
        let mut vec = Vec::<C>::with_capacity(offsets.len());
        for (dx, dy) in offsets {
            match self.resolve(x, y, *dx, *dy) {
                Some((x, y)) => {
                    let i = self.index(x, y);
                    vec.push(self.cells[i].clone())
                }
                None => vec.push(C::default()),
            }
        }
        vec
    }

    pub(crate) fn next_generation<R: Rule<C>>(&mut self, rule: &R) -> Result<(), Error> {
        let mut new_cells = Vec::with_capacity(self.width * self.height); // the pushes never reallocate
        let neighbourhood = rule.neighbourhood();
        for i in 0..self.height * self.width {
            let x = i % self.width;
            let y = i / self.width;
            let cell = rule.step(
                self.get(x, y)?,
                &self.neighbors_of(x, y, neighbourhood.neighbors()),
            )?;
            new_cells.push(cell);
        }
        self.cells = new_cells;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::test_utils::{SpreadRule, TestCell};

    fn full_grid(width: usize, height: usize, edge: EdgeMode) -> Grid<TestCell> {
        let mut grid = Grid::<TestCell>::new(width, height, edge).unwrap();
        for y in 0..height {
            for x in 0..width {
                grid.write(x, y, TestCell::Full).unwrap();
            }
        }
        grid
    }
    #[test]
    fn from_cells_rejects_a_wrong_number_of_cells() {
        let result = Grid::<TestCell>::from_cells(2, 2, EdgeMode::Dead, vec![TestCell::Empty; 3]);
        assert!(matches!(
            result,
            Err(Error::CellCountMismatch {
                expected: 4,
                got: 3
            })
        ));
    }

    #[test]
    fn new_rejects_zero_width_and_zero_height() {
        let zero_width = Grid::<TestCell>::new(0, 3, EdgeMode::Dead);
        let zero_height = Grid::<TestCell>::new(3, 0, EdgeMode::Dead);
        assert!(matches!(
            zero_width,
            Err(Error::InvalidDimensions {
                width: 0,
                height: 3
            })
        ));
        assert!(matches!(
            zero_height,
            Err(Error::InvalidDimensions {
                width: 3,
                height: 0
            })
        ));
    }

    #[test]
    fn get_rejects_x_equal_width_and_y_equal_height() {
        let grid = full_grid(3, 2, EdgeMode::Dead);
        assert!(matches!(grid.get(3, 0), Err(Error::OutOfBounds)));
        assert!(matches!(grid.get(0, 2), Err(Error::OutOfBounds)));
        assert!(grid.get(2, 1).is_ok());
    }
    #[test]
    fn write_rejects_x_equal_width_and_y_equal_height() {
        let mut grid = full_grid(3, 2, EdgeMode::Dead);
        assert!(matches!(
            grid.write(3, 0, TestCell::Full),
            Err(Error::OutOfBounds)
        ));
        assert!(matches!(
            grid.write(0, 2, TestCell::Full),
            Err(Error::OutOfBounds)
        ));
        assert!(grid.write(2, 1, TestCell::Empty).is_ok());
    }
    #[test]
    fn dead_edge_gives_default_off_every_side() {
        let grid = full_grid(3, 3, EdgeMode::Dead);
        // (x, y, dx, dy): left, right, top and bottom edge
        let cases = [(0, 1, -1, 0), (2, 1, 1, 0), (1, 0, 0, -1), (1, 2, 0, 1)];
        for (x, y, dx, dy) in cases {
            assert_eq!(grid.neighbors_of(x, y, &[(dx, dy)]), vec![TestCell::Empty]);
        }
    }
    #[test]
    fn dead_edge_keeps_neighbours_inside_the_grid() {
        let grid = full_grid(3, 3, EdgeMode::Dead);
        assert_eq!(grid.neighbors_of(1, 1, &[(-1, 0)]), vec![TestCell::Full]);
    }
    #[test]
    fn wrap_resolves_positions_on_non_square_grid() {
        let grid = Grid::<TestCell>::new(5, 3, EdgeMode::Wrap).unwrap();
        assert_eq!(grid.resolve(0, 0, -1, 0), Some((4, 0)));
        assert_eq!(grid.resolve(0, 0, 0, -1), Some((0, 2)));
        assert_eq!(grid.resolve(4, 2, 1, 1), Some((0, 0)));
    }
    #[test]
    fn wrap_reads_the_cell_on_the_opposite_edge() {
        let mut grid = Grid::<TestCell>::new(5, 3, EdgeMode::Wrap).unwrap();
        grid.write(4, 0, TestCell::Full).unwrap();
        assert_eq!(grid.neighbors_of(0, 0, &[(-1, 0)]), vec![TestCell::Full]);
    }

    #[test]
    fn display_has_newlines_between_rows() {
        let grid = full_grid(3, 3, EdgeMode::Dead);
        assert_eq!(grid.to_string(), "###\n###\n###");
    }
    #[test]
    fn next_generation_uses_only_the_old_generation() {
        let mut grid = Grid::<TestCell>::new(5, 1, EdgeMode::Dead).unwrap();
        grid.write(0, 0, TestCell::Full).unwrap();
        grid.next_generation(&SpreadRule).unwrap();
        let row: Vec<&TestCell> = (0..5).map(|x| grid.get(x, 0).unwrap()).collect();
        let (f, e) = (&TestCell::Full, &TestCell::Empty);
        assert_eq!(row, vec![f, f, e, e, e]);
    }

    // -- tests `random`

    #[test]
    fn random_grid_has_the_requested_size() {
        let grid = Grid::<TestCell>::random(4, 3, EdgeMode::Dead).unwrap();
        let text = grid.to_string();
        assert_eq!(text.lines().count(), 3);
        assert!(text.lines().all(|line| line.len() == 4));
    }

    #[test]
    fn random_grid_rejects_zero_width_and_zero_height() {
        let zero_width = Grid::<TestCell>::random(0, 3, EdgeMode::Dead);
        let zero_height = Grid::<TestCell>::random(3, 0, EdgeMode::Dead);
        assert!(matches!(zero_width, Err(Error::InvalidDimensions { .. })));
        assert!(matches!(zero_height, Err(Error::InvalidDimensions { .. })));
    }

    #[test]
    fn random_grid_rejects_a_size_that_overflows() {
        let result = Grid::<TestCell>::random(usize::MAX, 2, EdgeMode::Dead);
        assert!(matches!(result, Err(Error::InvalidDimensions { .. })));
    }

    // -- tests `paste_centered`

    #[test]
    fn paste_centered_with_an_even_number_of_free_cells_leaves_equal_margins() {
        let mut grid = empty_grid(6, 4);
        grid.paste_centered(&full_grid(2, 2, EdgeMode::Dead))
            .unwrap();
        assert_eq!(grid.to_string(), "......\n..##..\n..##..\n......");
    }

    #[test]
    fn paste_centered_with_an_odd_number_of_free_cells_leaves_the_extra_cell_on_the_right() {
        let mut grid = empty_grid(4, 3);
        grid.paste_centered(&full_grid(1, 1, EdgeMode::Dead))
            .unwrap();
        assert_eq!(grid.to_string(), "....\n.#..\n....");
    }

    // -- tests `paste`

    fn empty_grid(width: usize, height: usize) -> Grid<TestCell> {
        Grid::<TestCell>::new(width, height, EdgeMode::Dead).unwrap()
    }
    #[test]
    fn paste_copies_the_pattern_at_the_given_position() {
        let mut grid = empty_grid(5, 4);
        let pattern = full_grid(2, 2, EdgeMode::Dead);
        grid.paste(&pattern, 1, 1).unwrap();
        assert_eq!(grid.to_string(), ".....\n.##..\n.##..\n.....");
    }

    #[test]
    fn paste_keeps_the_orientation_of_the_pattern() {
        let mut pattern = empty_grid(2, 2);
        pattern.write(1, 0, TestCell::Full).unwrap(); // only the top-right cell is full
        let mut grid = empty_grid(4, 3);
        grid.paste(&pattern, 1, 1).unwrap();
        assert_eq!(grid.to_string(), "....\n..#.\n....");
    }

    #[test]
    fn paste_works_for_a_non_square_pattern() {
        let mut grid = empty_grid(5, 3);
        let pattern = full_grid(3, 1, EdgeMode::Dead);
        grid.paste(&pattern, 1, 2).unwrap();
        assert_eq!(grid.to_string(), ".....\n.....\n.###.");
    }

    #[test]
    fn paste_overwrites_covered_cells_including_with_empty_ones() {
        let mut grid = full_grid(3, 3, EdgeMode::Dead);
        let pattern = empty_grid(2, 1);
        grid.paste(&pattern, 0, 1).unwrap();
        assert_eq!(grid.to_string(), "###\n..#\n###");
    }

    #[test]
    fn a_pattern_that_fits_exactly_is_accepted() {
        let mut whole = empty_grid(3, 2);
        whole.paste(&full_grid(3, 2, EdgeMode::Dead), 0, 0).unwrap();
        assert_eq!(whole.to_string(), "###\n###");

        let mut corner = empty_grid(5, 4);
        corner
            .paste(&full_grid(2, 2, EdgeMode::Dead), 3, 2)
            .unwrap();
        assert_eq!(corner.get(4, 3).unwrap(), &TestCell::Full);
    }

    #[test]
    fn a_pattern_one_cell_too_wide_does_not_fit() {
        let mut grid = empty_grid(5, 4);
        let result = grid.paste(&full_grid(2, 2, EdgeMode::Dead), 4, 0);
        assert!(matches!(result, Err(Error::PatternDoesNotFit { .. })));
    }
    #[test]
    fn a_pattern_one_cell_too_tall_does_not_fit() {
        let mut grid = empty_grid(5, 4);
        let result = grid.paste(&full_grid(2, 2, EdgeMode::Dead), 0, 3);
        assert!(matches!(result, Err(Error::PatternDoesNotFit { .. })));
    }

    #[test]
    fn a_huge_position_is_an_error_and_not_an_overflow() {
        let mut grid = empty_grid(5, 4);
        let result = grid.paste(&full_grid(2, 2, EdgeMode::Dead), usize::MAX, 0);
        assert!(matches!(result, Err(Error::PatternDoesNotFit { .. })));
    }

    #[test]
    fn a_failed_paste_leaves_the_grid_unchanged() {
        let mut grid = empty_grid(5, 4);
        let before = grid.to_string();
        let _ = grid.paste(&full_grid(2, 2, EdgeMode::Dead), 4, 3);
        assert_eq!(grid.to_string(), before);
    }

    #[test]
    fn live_cells_counts_the_cells_that_differ_from_the_default() {
        let mut grid = empty_grid(5, 4);
        assert_eq!(grid.live_cells(), 0);
        grid.write(1, 1, TestCell::Full).unwrap();
        grid.write(4, 3, TestCell::Full).unwrap();
        assert_eq!(grid.live_cells(), 2);
        assert_eq!(full_grid(3, 2, EdgeMode::Dead).live_cells(), 6);
    }
}
