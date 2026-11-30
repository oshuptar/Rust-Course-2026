use super::{cell::Cell, grid::Grid, rule::Rule};
use crate::core::error::Error;

pub struct Simulation<C: Cell, R: Rule<C>> {
    rule: R,
    grid: Grid<C>,
    generation: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    pub fn new(rule: R, grid: Grid<C>) -> Self {
        Simulation {
            rule,
            grid,
            generation: 0,
        }
    }
    pub fn run_generation(&mut self) -> Result<(), Error> {
        self.grid.next_generation(&self.rule)?;
        self.generation += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::EdgeMode;
    use crate::core::test_utils::{FailingRule, FillRule, TestCell};
    fn simulation<R: Rule<TestCell>>(rule: R) -> Simulation<TestCell, R> {
        let grid = Grid::<TestCell>::new(2, 2, EdgeMode::Dead).unwrap();
        Simulation::new(rule, grid)
    }

    #[test]
    fn new_simulation_starts_at_generation_zero() {
        assert_eq!(simulation(FillRule).generation, 0);
    }

    #[test]
    fn each_generation_increments_the_counter() {
        let mut sim = simulation(FillRule);
        sim.run_generation().unwrap();
        sim.run_generation().unwrap();
        assert_eq!(sim.generation, 2);
    }
    #[test]
    fn run_generation_applies_the_rule_to_the_grid() {
        let mut sim = simulation(FillRule);
        assert_eq!(sim.grid.get(1, 1).unwrap(), &TestCell::Empty);
        sim.run_generation().unwrap();
        assert_eq!(sim.grid.get(0, 0).unwrap(), &TestCell::Full);
        assert_eq!(sim.grid.get(1, 1).unwrap(), &TestCell::Full);
    }
    #[test]
    fn failed_step_keeps_the_generation_and_the_grid() {
        let mut sim = simulation(FailingRule);
        let result = sim.run_generation();
        assert!(matches!(result, Err(Error::WrongNeighbourCount { .. })));
        assert_eq!(sim.generation, 0);
        assert_eq!(sim.grid.get(0, 0).unwrap(), &TestCell::Empty);
    }
}
