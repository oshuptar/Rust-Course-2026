//! Shared helpers for tests. Compiled only with `cargo test`.

use super::{
    cell::Cell,
    error::Error,
    neighbourhood::Neighbourhood,
    rule::Rule,
};

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) enum TestCell {
    #[default]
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

pub(crate) struct FillRule;
impl Rule<TestCell> for FillRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }
    fn step(&self, _cell: &TestCell, _neighbours: &[TestCell]) -> Result<TestCell, Error> {
        Ok(TestCell::Full)
    }
}
pub(crate) struct FailingRule;
impl Rule<TestCell> for FailingRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }
    fn step(&self, _cell: &TestCell, _neighbours: &[TestCell]) -> Result<TestCell, Error> {
        Err(Error::WrongNeighbourCount {
            expected: 4,
            got: 0,
        })
    }
}
