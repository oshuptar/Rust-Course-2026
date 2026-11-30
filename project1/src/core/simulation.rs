use super::{cell::Cell, grid::Grid, rule::Rule};

pub struct Simulation<C: Cell, R: Rule<C>> {
    rule: R,
    grid: Grid<C>,
    generation: usize,
}
