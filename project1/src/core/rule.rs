use super::{cell::Cell, error::Error, neighbourhood::Neighbourhood};
pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;

    /// Callers must make sure that the `neighbours.len()` is consistent with `neighbourhood().neighbours().len()` by calling `step()`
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
