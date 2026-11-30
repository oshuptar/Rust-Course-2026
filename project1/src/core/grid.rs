use super::{cell::Cell, error::Error, rule::Rule};
use std::fmt::{Display, Formatter, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeMode {
    Dead,
    Wrap,
}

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
            return Err(Error::GridInitialisationError);
        }
        Ok(Grid::<C> {
            width,
            height,
            edge_mode,
            cells: vec![C::default(); width * height],
        })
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

    pub fn next_generation<R: Rule<C>>(&mut self, rule: &R) -> Result<(), Error> {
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

    #[derive(Debug, Clone, PartialEq)]
    enum TestCell {
        Empty,
        Full,
    }
    impl Cell for TestCell {
        fn default() -> Self {
            TestCell::Empty
        }
        fn to_char(&self) -> char {
            match self {
                TestCell::Empty => '.',
                TestCell::Full => '#',
            }
        }
        fn from_char(c: char) -> Option<Self> {
            match c {
                '.' => Some(TestCell::Empty),
                '#' => Some(TestCell::Full),
                _ => None,
            }
        }
    }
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
    fn new_rejects_zero_width_and_zero_height() {
        let zero_width = Grid::<TestCell>::new(0, 3, EdgeMode::Dead);
        let zero_height = Grid::<TestCell>::new(3, 0, EdgeMode::Dead);
        assert!(matches!(zero_width, Err(Error::GridInitialisationError)));
        assert!(matches!(zero_height, Err(Error::GridInitialisationError)));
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
        let mut grid = full_grid(3, 3, EdgeMode::Dead);
        assert_eq!(grid.to_string(), "###\n###\n###");
    }

    // TODO: define a small rule (e.g. Life) and test that next_generation computes
    // every new state from the old generation only, not from already updated cells.
    #[test]
    #[ignore = "needs a real rule"]
    fn next_generation_uses_only_the_old_generation() {
        todo!()
    }
}
