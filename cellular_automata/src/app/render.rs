use cellular_automata::{Cell, Error, Grid};
use std::fmt::Display;
use std::time::Duration;
use std::{fmt, io, thread};

fn clear_terminal<W: io::Write>(out: &mut W) -> Result<(), Error> {
    write!(out, "\x1b[2J\x1b[H")?; //ANSI code that clears the screen and puts the cursor at the top-left.
    Ok(())
}
fn render_grid<W: io::Write, C: Cell>(out: &mut W, grid: &Grid<C>) -> Result<(), Error> {
    write!(out, "{grid}")?;
    Ok(())
}

/// A cycle found by the analysis: its period and the generation where it was detected.
pub(crate) struct Cycle {
    pub(crate) period: usize,
    pub(crate) detected_at: usize,
}

impl Display for Cycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.period {
            1 => write!(
                f,
                "Still life (detected at generation {})",
                self.detected_at
            ),
            period => write!(
                f,
                "Oscillator, period {period} (detected at generation {})",
                self.detected_at
            ),
        }
    }
}

fn render_cycle<W: io::Write>(out: &mut W, cycle: Option<&Cycle>) -> Result<(), Error> {
    if let Some(cycle) = cycle {
        write!(out, "\n{cycle}")?;
    }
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
    cycle: Option<&Cycle>,
    delay_ms: usize,
) -> Result<(), Error> {
    clear_terminal(out)?;
    render_grid(out, grid)?;
    render_step(out, step)?;
    render_cycle(out, cycle)?;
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

        render(&mut out, &grid, 7, None, 0).unwrap();

        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("\x1b[2J\x1b[H"));
        assert!(text.contains(&grid.to_string()));
        assert!(text.ends_with("Step: 7"));
    }

    #[test]
    fn render_shows_the_cycle_under_the_step_when_there_is_one() {
        let grid = Grid::<LifeCell>::new(3, 2, EdgeMode::Dead).unwrap();
        let mut still: Vec<u8> = Vec::new();
        let mut oscillator: Vec<u8> = Vec::new();

        let cycle = Cycle {
            period: 1,
            detected_at: 4,
        };
        render(&mut still, &grid, 7, Some(&cycle), 0).unwrap();
        let cycle = Cycle {
            period: 2,
            detected_at: 3,
        };
        render(&mut oscillator, &grid, 7, Some(&cycle), 0).unwrap();

        assert!(
            String::from_utf8(still)
                .unwrap()
                .ends_with("Step: 7\nStill life (detected at generation 4)")
        );
        assert!(
            String::from_utf8(oscillator)
                .unwrap()
                .ends_with("Step: 7\nOscillator, period 2 (detected at generation 3)")
        );
    }

    #[test]
    fn render_shows_no_cycle_text_without_a_cycle() {
        let grid = Grid::<LifeCell>::new(3, 2, EdgeMode::Dead).unwrap();
        let mut out: Vec<u8> = Vec::new();
        render(&mut out, &grid, 0, None, 0).unwrap();
        assert!(!String::from_utf8(out).unwrap().contains("detected"));
    }
}
