use thiserror::Error; // this library generates Display trait and Error trait implementations from attributes
#[derive(Debug, Error)]
pub enum Error {
    #[error("Error: the index is out of bounds!")]
    OutOfBounds,

    #[error(
        "invalid grid size {width}x{height}: both sides must be greater than zero and the cell count must fit in memory"
    )]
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

    #[error(
        "pattern of size {pattern_width}x{pattern_height} does not fit at ({x}, {y}) in a grid of size {width}x{height}"
    )]
    PatternDoesNotFit {
        x: usize,
        y: usize,
        pattern_width: usize,
        pattern_height: usize,
        width: usize,
        height: usize,
    },

    #[error("could not read file: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    fn failing_io() -> Result<(), Error> {
        Err(io::Error::new(io::ErrorKind::NotFound, "no such file"))?;
        Ok(())
    }

    #[test]
    fn an_io_error_is_converted_into_error_io_by_the_question_mark() {
        match failing_io() {
            Err(Error::Io(inner)) => assert_eq!(inner.kind(), io::ErrorKind::NotFound),
            other => panic!("expected Error::Io, got {other:?}"),
        }
    }

    #[test]
    fn the_io_error_message_contains_the_original_message() {
        let error = Error::from(io::Error::new(io::ErrorKind::NotFound, "no such file"));
        assert_eq!(error.to_string(), "could not read file: no such file");
    }
}
