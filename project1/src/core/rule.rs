use super::{cell::Cell, error::Error, neighbourhood::Neighbourhood};
pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;

    // A wrong-length slice is a violated contract between the grid and the rule
    fn step(&self, cell: &C, neighbors: &[C]) -> Result<C, Error>;
}
