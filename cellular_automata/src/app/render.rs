use cellular_automata::{Cell, Error, Grid};
use std::time::Duration;
use std::{io, thread};

fn clear_terminal<W: io::Write>(out: &mut W) -> Result<(), Error> {
    write!(out, "\x1b[2J\x1b[H")?; //ANSI code that clears the screen and puts the cursor at the top-left.
    Ok(())
}
fn render_grid<W: io::Write, C: Cell>(out: &mut W, grid: &Grid<C>) -> Result<(), Error> {
    write!(out, "{grid}")?;
    Ok(())
}

fn render_step<W: io::Write>(out: &mut W, step: usize) -> Result<(), Error> {
    write!(out, "\nStep: {step}")?;
    Ok(())
}
pub(crate) fn render<W: io::Write, C: Cell>(
    out: &mut W,
    grid: &Grid<C>,
    step: usize,
    delay_ms: usize,
) -> Result<(), Error> {
    clear_terminal(out)?;
    render_grid(out, grid)?;
    render_step(out, step)?;
    out.flush()?; // stdout is line-buffered
    thread::sleep(Duration::from_millis(delay_ms as u64));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cellular_automata::{EdgeMode, LifeCell};

    #[test]
    fn render_writes_the_clear_code_the_grid_and_the_step_to_the_writer() {
        let grid = Grid::<LifeCell>::new(3, 2, EdgeMode::Dead).unwrap();
        let mut out: Vec<u8> = Vec::new();

        render(&mut out, &grid, 7, 0).unwrap();

        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("\x1b[2J\x1b[H"));
        assert!(text.contains(&grid.to_string()));
        assert!(text.ends_with("Step: 7"));
    }
}
