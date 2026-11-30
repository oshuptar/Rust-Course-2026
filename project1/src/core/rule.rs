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
    #[derive(Debug, Clone, PartialEq, Default)]
    struct Dummy;
    impl Cell for Dummy {
        fn default() -> Self {
            Dummy
        }
        fn to_char(&self) -> char {
            '.'
        }
        fn from_char(_c: char) -> Option<Self> {
            Some(Dummy)
        }
    }
    struct MooreRule;
    impl Rule<Dummy> for MooreRule {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::Moore
        }
        fn step(&self, _cell: &Dummy, neighbours: &[Dummy]) -> Result<Dummy, Error> {
            self.check_neighbours(neighbours)?;
            Ok(Dummy)
        }
    }
    #[test]
    fn accepts_the_expected_number_of_neighbours() {
        assert!(MooreRule.check_neighbours(&vec![Dummy; 8]).is_ok());
    }
    #[test]
    fn rejects_a_wrong_number_of_neighbours() {
        let result = MooreRule.check_neighbours(&vec![Dummy; 4]);
        assert!(matches!(
            result,
            Err(Error::WrongNeighbourCount {
                expected: 8,
                got: 4
            })
        ));
    }
}
