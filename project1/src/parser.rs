use crate::core::cell::Cell;
use crate::core::error::Error;
use crate::core::error::Error::RowsOfDifferentLength;

fn parse_row<C: Cell>(line: &str, line_number: usize) -> Result<Vec<C>, Error> {
    line.chars()
        .enumerate()
        .map(|(column, symbol)| {
            C::from_char(symbol).ok_or(Error::UnknownSymbol {
                symbol,
                row: line_number + 1,
                column: column + 1,
            })
        })
        .collect()
}

#[derive(Debug)]
pub struct Pattern<C: Cell> {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) cells: Vec<C>,
}

pub fn parse_pattern<C: Cell>(text: &str) -> Result<Pattern<C>, Error> {
    let height = text.lines().count();
    let mut width = Option::None;
    let mut cells: Vec<C> = Vec::<C>::new();
    for (line_number, line_content) in text.lines().enumerate() {
        let row: Vec<C> = parse_row(line_content, line_number)?;
        if row.len() != *width.get_or_insert(row.len()) {
            return Err(RowsOfDifferentLength);
        }
        cells.extend(row) // extend consumes the vector, while append just moves the elements
    }
    let Some(width) = width.filter(|w| *w > 0) else {
        return Err(Error::EmptyPattern);
    };
    Ok(Pattern {
        width,
        height,
        cells,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::{EdgeMode, Grid};
    use crate::core::test_utils::{SpreadRule, TestCell};
    fn parse(text: &str) -> Result<Grid<TestCell>, Error> {
        grid_from(text, EdgeMode::Dead)
    }
    fn grid_from(text: &str, edge_mode: EdgeMode) -> Result<Grid<TestCell>, Error> {
        Grid::from_pattern(parse_pattern::<TestCell>(text)?, edge_mode)
    }
    #[test]
    fn parse_row_converts_symbols_in_order() {
        let row = parse_row::<TestCell>(".#.", 0).unwrap();
        assert_eq!(row, vec![TestCell::Empty, TestCell::Full, TestCell::Empty]);
    }
    #[test]
    fn parse_row_of_an_empty_line_is_empty() {
        assert!(parse_row::<TestCell>("", 0).unwrap().is_empty());
    }
    #[test]
    fn parse_row_reports_one_based_row_and_column() {
        let result = parse_row::<TestCell>(".#x", 4);
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol {
                symbol: 'x',
                row: 5,
                column: 3
            })
        ));
    }
    #[test]
    fn parse_row_reports_the_first_unknown_symbol() {
        let result = parse_row::<TestCell>("x.y", 0);
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol {
                symbol: 'x',
                row: 1,
                column: 1
            })
        ));
    }
    #[test]
    fn the_pattern_has_the_size_of_the_text() {
        let pattern = parse_pattern::<TestCell>("..#\n#..").unwrap();
        assert_eq!((pattern.width, pattern.height), (3, 2));
        assert_eq!(pattern.cells.len(), 6);
    }
    #[test]
    fn the_grid_is_sized_to_the_text() {
        let grid = parse("..#\n#..").unwrap();
        assert_eq!(grid.to_string(), "..#\n#..");
        assert!(grid.get(2, 1).is_ok());
        assert!(matches!(grid.get(3, 0), Err(Error::OutOfBounds)));
        assert!(matches!(grid.get(0, 2), Err(Error::OutOfBounds)));
    }
    #[test]
    fn a_trailing_newline_does_not_add_a_row() {
        assert_eq!(parse("#.\n.#\n").unwrap().to_string(), "#.\n.#");
    }
    #[test]
    fn windows_line_endings_are_accepted() {
        assert_eq!(parse("#.\r\n.#").unwrap().to_string(), "#.\n.#");
    }
    #[test]
    fn the_given_edge_mode_is_kept() {
        let mut wrap = grid_from("#..", EdgeMode::Wrap).unwrap();
        let mut dead = grid_from("#..", EdgeMode::Dead).unwrap();
        wrap.next_generation(&SpreadRule).unwrap();
        dead.next_generation(&SpreadRule).unwrap();
        assert_eq!(wrap.to_string(), "###");
        assert_eq!(dead.to_string(), "##.");
    }
    #[test]
    fn an_unknown_symbol_is_reported_with_line_and_column() {
        let result = parse(".#\n.x");
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol {
                symbol: 'x',
                row: 2,
                column: 2
            })
        ));
    }
    #[test]
    fn rows_of_different_lengths_are_rejected() {
        assert!(matches!(parse(".#\n."), Err(Error::RowsOfDifferentLength)));
        assert!(matches!(parse(".\n.#"), Err(Error::RowsOfDifferentLength)));
    }
    #[test]
    fn a_blank_line_inside_the_pattern_is_a_row_of_different_length() {
        assert!(matches!(
            parse(".#\n\n.#"),
            Err(Error::RowsOfDifferentLength)
        ));
    }
    #[test]
    fn an_empty_text_is_an_empty_pattern() {
        assert!(matches!(parse(""), Err(Error::EmptyPattern)));
    }
    #[test]
    fn a_text_of_only_a_newline_is_an_empty_pattern() {
        assert!(matches!(parse("\n"), Err(Error::EmptyPattern)));
    }
}
