//! Shared helpers for tests. Compiled only with `cargo test`.

use super::{cell::Cell, neighbourhood::Neighbourhood, rule::Rule};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TestCell {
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

    fn random() -> Self {
        if rand::random_bool(0.5) {
            TestCell::Full
        } else {
            TestCell::Empty
        }
    }
}

pub(crate) struct FillRule;
impl Rule<TestCell> for FillRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }
    fn compute(&self, _cell: &TestCell, _neighbours: &[TestCell]) -> TestCell {
        TestCell::Full
    }
}

/// Becomes `Full` if the cell or any neighbour is `Full`: it spreads by one cell per generation.
pub(crate) struct SpreadRule;

impl Rule<TestCell> for SpreadRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn compute(&self, cell: &TestCell, neighbours: &[TestCell]) -> TestCell {
        if *cell == TestCell::Full || neighbours.contains(&TestCell::Full) {
            TestCell::Full
        } else {
            TestCell::Empty
        }
    }
}
