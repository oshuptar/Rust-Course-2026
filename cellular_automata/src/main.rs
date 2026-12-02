mod app;

use crate::app::render::{Cycle, render};
use app::cli::{Args, RuleName};
use app::loader::load_pattern;
use cellular_automata::{
    AntCell, BrainCell, BriansBrainRule, Cell, CycleDetector, Error, Grid, LangtonsAntRule,
    LifeCell, LifeRule, Rule, Simulation,
};
use clap::Parser;
use std::io::{self, Write};

fn build_grid<C: Cell>(args: &Args) -> Result<Grid<C>, Error> {
    let grid = match &args.path {
        None => Grid::<C>::random(args.width, args.height, args.edge_mode.into())?,
        Some(path) => {
            let mut grid = Grid::<C>::new(args.width, args.height, args.edge_mode.into())?;
            let pattern = load_pattern::<C>(path)?;
            let pattern_grid = Grid::from_pattern(pattern, args.edge_mode.into())?;
            grid.paste_centered(&pattern_grid)?;
            grid
        }
    };
    Ok(grid)
}

/// The cell type is fixed by the rule, so the rule picks the generic parameters.
fn run_with<C: Cell, R: Rule<C>, W: Write>(out: &mut W, rule: R, args: &Args) -> Result<(), Error> {
    let grid = build_grid(args)?;
    let mut detector = args.analyse.then(|| CycleDetector::new(&grid));
    let mut cycle: Option<Cycle> = None;
    let mut simulation = Simulation::new(rule, grid);
    for step in 0..args.steps {
        render(out, simulation.get_grid(), step, cycle.as_ref(), args.delay)?;
        simulation.run_generation()?;
        if cycle.is_none()  {
            let generation = step + 1;
            cycle = detector
                .as_mut()
                .and_then(|detector| detector.observe(simulation.get_grid(), generation))
                .map(|period| Cycle {
                    period,
                    detected_at: generation,
                });
        }
    }
    Ok(())
}

fn run<W: Write>(out: &mut W, args: &Args) -> Result<(), Error> {
    match args.rule {
        RuleName::Life => run_with::<LifeCell, _, _>(out, LifeRule, args),
        RuleName::BrainsBrain => run_with::<BrainCell, _, _>(out, BriansBrainRule, args),
        RuleName::LangtonsAnt => run_with::<AntCell, _, _>(out, LangtonsAntRule, args),
    }
}

fn main() {
    if let Err(error) = run(&mut io::stdout().lock(), &Args::parse()) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn args(extra: &[&str]) -> Args {
        let mut line = vec!["cellular-automata", "--rule", "life", "--edge-mode", "dead"];
        line.extend_from_slice(extra);
        Args::try_parse_from(line).unwrap()
    }

    /// Writes a pattern file with a name that is unique to this test and process.
    fn pattern_file(name: &str, text: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "cellular_automata_{}_{name}.txt",
            std::process::id()
        ));
        std::fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn without_a_path_the_grid_is_random_and_has_the_requested_size() {
        let grid = build_grid::<LifeCell>(&args(&["--width", "7", "--height", "3"])).unwrap();
        let text = grid.to_string();
        assert_eq!(text.lines().count(), 3);
        assert!(text.lines().all(|line| line.len() == 7));
    }

    #[test]
    fn a_pattern_is_placed_in_the_center_of_an_empty_grid() {
        let path = pattern_file("centered", "##\n##");
        let path_arg = path.to_str().unwrap();
        let grid = build_grid::<LifeCell>(&args(&[
            "--width", "6", "--height", "4", "--path", path_arg,
        ]));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(grid.unwrap().to_string(), "......\n..##..\n..##..\n......");
    }

    #[test]
    fn a_pattern_larger_than_the_grid_is_an_error() {
        let path = pattern_file("too_large", "###\n###");
        let path_arg = path.to_str().unwrap();
        let result = build_grid::<LifeCell>(&args(&[
            "--width", "2", "--height", "2", "--path", path_arg,
        ]));
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(result, Err(Error::PatternDoesNotFit { .. })));
    }

    #[test]
    fn a_missing_file_is_an_io_error() {
        let result = build_grid::<LifeCell>(&args(&["--path", "/no/such/pattern.txt"]));
        assert!(matches!(result, Err(Error::Io(_))));
    }

    #[test]
    fn a_pattern_with_an_unknown_symbol_is_an_error() {
        let path = pattern_file("unknown_symbol", "#x");
        let path_arg = path.to_str().unwrap();
        let result = build_grid::<LifeCell>(&args(&["--path", path_arg]));
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(result, Err(Error::UnknownSymbol { .. })));
    }

    #[test]
    fn a_zero_sized_grid_is_an_error() {
        let result = build_grid::<LifeCell>(&args(&["--width", "0"]));
        assert!(matches!(result, Err(Error::InvalidDimensions { .. })));
    }

    #[test]
    fn run_executes_every_rule_for_the_given_number_of_steps() {
        for rule in ["life", "brains-brain", "langtons-ant"] {
            let args = Args::try_parse_from([
                "cellular-automata",
                "--rule",
                rule,
                "--edge-mode",
                "wrap",
                "--steps",
                "5",
                "--delay",
                "0",
            ])
            .unwrap();
            let mut out: Vec<u8> = Vec::new();
            assert!(run(&mut out, &args).is_ok(), "rule {rule} failed");
            assert!(!out.is_empty(), "rule {rule} rendered nothing");
        }
    }

    #[test]
    fn an_unknown_rule_is_rejected_by_the_argument_parser() {
        let result =
            Args::try_parse_from(["cellular-automata", "--rule", "nope", "--edge-mode", "dead"]);
        assert!(result.is_err());
    }

    #[test]
    fn analyse_shows_the_oscillator_on_every_frame_after_it_was_detected() {
        let path = pattern_file("blinker", "###");
        let args = args(&[
            "--width",
            "5",
            "--height",
            "5",
            "--steps",
            "10",
            "--delay",
            "0",
            "--analyse",
            "--path",
            path.to_str().unwrap(),
        ]);
        let mut out: Vec<u8> = Vec::new();
        let result = run(&mut out, &args);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_ok());
        let text = String::from_utf8(out).unwrap();
        // detected at generation 3, so the frames of generations 3..=9 show it
        let message = "Oscillator, period 2 (detected at generation 3)";
        assert_eq!(text.matches(message).count(), 7);
        assert!(
            text.contains("Step: 9"),
            "the run should not stop at the detection"
        );
    }

    #[test]
    fn analyse_shows_the_still_life_on_every_frame_after_it_was_detected() {
        let path = pattern_file("block", "##\n##");
        let args = args(&[
            "--width",
            "6",
            "--height",
            "6",
            "--steps",
            "5",
            "--delay",
            "0",
            "--analyse",
            "--path",
            path.to_str().unwrap(),
        ]);
        let mut out: Vec<u8> = Vec::new();
        let result = run(&mut out, &args);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_ok());
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            text.matches("Still life (detected at generation 1)")
                .count(),
            4
        );
    }

    #[test]
    fn without_analyse_the_run_does_not_stop_early() {
        let args = args(&[
            "--steps", "6", "--delay", "0", "--width", "5", "--height", "5",
        ]);
        let mut out: Vec<u8> = Vec::new();
        assert!(run(&mut out, &args).is_ok());
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("Step: 5"));
        assert!(!text.contains("detected"));
    }
}
