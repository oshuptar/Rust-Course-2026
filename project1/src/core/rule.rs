use super::{cell::Cell, error::Error, neighbourhood::Neighbourhood};
pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;

    // A wrong-length slice is a violated contract between the grid and the rule
    fn step(&self, cell: &C, neighbors: &[C]) -> Result<C, Error>;

    /// Checks that `neighbours` has the length this rule's neighbourhood requires.
    fn check_neighbours(&self, neighbours: &[C]) -> Result<(), Error> {
        let expected = self.neighbourhood().neighbors().len();
        if neighbours.len() != expected {
            return Err(Error::WrongNeighbourCount {
                expected,
                got: neighbours.len(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::test_utils::{FillRule, TestCell};
    #[test]
    fn accepts_the_expected_number_of_neighbours() {
        assert!(FillRule.check_neighbours(&vec![TestCell::Full; 4]).is_ok());
    }
    #[test]
    fn rejects_a_wrong_number_of_neighbours() {
        let result = FillRule.check_neighbours(&vec![TestCell::Full; 8]);
        assert!(matches!(
            result,
            Err(Error::WrongNeighbourCount {
                expected: 4,
                got: 8
            })
        ));
    }
}
