use super::{cell::Cell, grid::Grid};

/// Detects that a simulation has entered a cycle (a still life or an oscillator),
/// using Brent's algorithm.
pub struct CycleDetector<C: Cell> {
    snapshot: Grid<C>,
    snapshot_generation: usize,
    window: usize,
}

impl<C: Cell> CycleDetector<C> {
    pub fn new(start: &Grid<C>) -> Self {
        CycleDetector {
            snapshot: start.clone(),
            snapshot_generation: 0,
            window: 1,
        }
    }

    /// Call once per generation, in order, with the grid after that generation
    /// (`generation >= 1`).
    pub fn observe(&mut self, grid: &Grid<C>, generation: usize) -> Option<usize> {
        if *grid == self.snapshot {
            return Some(generation - self.snapshot_generation);
        }
        if generation - self.snapshot_generation == self.window {
            self.snapshot = grid.clone();
            self.snapshot_generation = generation;
            self.window *= 2;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automata::life::{LifeCell, LifeRule};
    use crate::core::grid::EdgeMode;

    fn life_grid(size: usize, edge: EdgeMode, alive: &[(usize, usize)]) -> Grid<LifeCell> {
        let mut grid = Grid::<LifeCell>::new(size, size, edge).unwrap();
        for &(x, y) in alive {
            grid.write(x, y, LifeCell::Alive).unwrap();
        }
        grid
    }

    /// Runs the grid for at most `limit` generations and returns
    /// the first result of the detector with the generation it was found at.
    fn find_cycle(mut grid: Grid<LifeCell>, limit: usize) -> Option<(usize, usize)> {
        let mut detector = CycleDetector::new(&grid);
        for generation in 1..=limit {
            grid.next_generation(&LifeRule).unwrap();
            if let Some(period) = detector.observe(&grid, generation) {
                return Some((period, generation));
            }
        }
        None
    }

    #[test]
    fn a_block_is_a_still_life_with_period_one() {
        let block = life_grid(6, EdgeMode::Dead, &[(2, 2), (3, 2), (2, 3), (3, 3)]);
        assert_eq!(find_cycle(block, 10), Some((1, 1)));
    }

    #[test]
    fn a_blinker_is_an_oscillator_with_period_two() {
        let blinker = life_grid(5, EdgeMode::Dead, &[(1, 2), (2, 2), (3, 2)]);
        assert_eq!(find_cycle(blinker, 10), Some((2, 3)));
    }

    #[test]
    fn a_start_state_that_is_not_part_of_the_cycle_still_gives_the_period() {
        let single = life_grid(5, EdgeMode::Dead, &[(2, 2)]);
        assert_eq!(find_cycle(single, 10), Some((1, 2)));
    }

    #[test]
    fn a_wrapping_glider_has_no_cycle_within_a_short_run() {
        // On a 10x10 torus a glider returns after 40 generations.
        let glider = life_grid(
            10,
            EdgeMode::Wrap,
            &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)],
        );
        assert_eq!(find_cycle(glider, 30), None);
    }

    #[test]
    fn a_wrapping_glider_is_found_with_its_period_in_the_end() {
        let glider = life_grid(
            10,
            EdgeMode::Wrap,
            &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)],
        );
        let (period, _) = find_cycle(glider, 200).unwrap();
        assert_eq!(period, 40);
    }
}
