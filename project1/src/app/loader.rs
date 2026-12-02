use project1::{Cell, Error, Pattern, parse_pattern};
use std::path::Path;

pub fn load_pattern<C: Cell>(path: &Path) -> Result<Pattern<C>, Error> {
    let text = std::fs::read_to_string(path)?;
    parse_pattern(&text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use project1::LifeCell;

    #[test]
    fn reading_a_missing_file_gives_an_io_error() {
        let result = load_pattern::<LifeCell>(Path::new("/no/such/pattern.txt"));
        assert!(matches!(result, Err(Error::Io(_))));
    }
}
