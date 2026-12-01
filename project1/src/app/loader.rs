use project1::{Cell, Error, Pattern, parse_pattern};
use std::path::Path;

pub fn load_pattern<C: Cell>(path: &Path) -> Result<Pattern<C>, Error> {
    let text = std::fs::read_to_string(path)?;
    parse_pattern(&text)
}
