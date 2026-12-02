pub(crate) mod analysis;
pub(crate) mod cell;
pub(crate) mod error;
pub(crate) mod grid;
pub(crate) mod neighbourhood;
pub(crate) mod rule;
pub(crate) mod simulation;

#[cfg(test)]
pub(crate) mod test_utils; // module that is compiled only when running tests
