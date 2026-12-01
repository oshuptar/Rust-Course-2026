use thiserror::Error; // this library generates Display trait and Error trait implementations from attributes
#[derive(Debug, Error)]
pub enum Error {
    #[error("Error: the index is out of bounds!")]
    OutOfBounds,

    #[error("invalid grid size {width}x{height}: both sides must be greater than zero and the cell count must fit in memory")]
    InvalidDimensions { width: usize, height: usize },

    #[error("expected {expected} cells for this grid size, got {got}")]
    CellCountMismatch { expected: usize, got: usize },

    #[error("Error: wrong neighbor count for a rule! Expected: {expected}. Got: {got}")]
    WrongNeighbourCount { expected: usize, got: usize },

    #[error("Error: unknown symbol: {symbol} on row: {row}; column {column}")]
    UnknownSymbol {
        symbol: char,
        row: usize,
        column: usize,
    },

    #[error("Error: the input text is not grid sized")]
    RowsOfDifferentLength,

    #[error("Error: empty pattern was provided")]
    EmptyPattern,
}
