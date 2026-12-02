use super::{cell::Cell, error::Error, neighbourhood::Neighbourhood};
pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;

    /// Callers must make sure that the `neighbours.len()` is consistent with `neighbourhood().neighbours().len()` by calling `step()`
    ///
    /// `neighbors[i]` is the state of the neighbour at offset `neighbourhood().neighbors()[i]`.
    /// So the neighbours come in the order of `Neighbourhood::neighbors`: clockwise from the west
    /// (Moore: W, NW, N, NE, E, SE, S, SW; von Neumann: W, N, E, S). A neighbour outside the grid
    /// keeps its place in the slice. Its state is `C::default()` in `Dead` mode. In `Wrap` mode
    /// it is the state of the cell on the opposite edge.
    fn compute(&self, cell: &C, neighbors: &[C]) -> C;
    fn count_neighbours_in_state(neighbours: &[C], state: &C) -> usize {
        neighbours.iter().fold(0, |counter, neighbour| {
            if neighbour == state {
                counter + 1
            } else {
                counter
            }
        })
    }
}

pub trait Step<C: Cell> {
    fn step(&self, cell: &C, neighbours: &[C]) -> Result<C, Error>;
}

impl<C: Cell, R: Rule<C>> Step<C> for R {
    fn step(&self, cell: &C, neighbours: &[C]) -> Result<C, Error> {
        let expected = self.neighbourhood().neighbors().len();
        if neighbours.len() != expected {
            return Err(Error::WrongNeighbourCount {
                expected,
                got: neighbours.len(),
            });
        }
        Ok(self.compute(cell, neighbours))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::test_utils::{FillRule, TestCell};
    #[test]
    fn accepts_the_expected_number_of_neighbours() {
        assert!(
            FillRule
                .step(&TestCell::Full, &vec![TestCell::Full; 4])
                .is_ok()
        );
    }
    #[test]
    fn rejects_a_wrong_number_of_neighbours() {
        let result = FillRule.step(&TestCell::Full, &vec![TestCell::Full; 8]);
        assert!(matches!(
            result,
            Err(Error::WrongNeighbourCount {
                expected: 4,
                got: 8
            })
        ));
    }
}
