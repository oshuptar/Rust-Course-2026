use cellular_automata::EdgeMode;
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum RuleName {
    Life,
    BrainsBrain,
    LangtonsAnt,
}

// The edge mode has to be mirrored, to add the support for clap
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum EdgeModeArg {
    Dead,
    Wrap,
}

impl From<EdgeModeArg> for EdgeMode {
    fn from(arg: EdgeModeArg) -> Self {
        match arg {
            EdgeModeArg::Dead => EdgeMode::Dead,
            EdgeModeArg::Wrap => EdgeMode::Wrap,
        }
    }
}

/// Runs a cellular automaton (Life, Brian's Brain or Langton's ant) on a grid.
#[derive(Parser)]
pub(crate) struct Args {
    /// Which automaton to run
    #[arg(long, value_enum, ignore_case = true)]
    pub(crate) rule: RuleName,

    /// Pattern file; the grid is filled randomly if omitted
    #[arg(long)]
    pub(crate) path: Option<PathBuf>,

    /// Grid width in cells
    #[arg(long, default_value_t = 10)]
    pub(crate) width: usize,

    /// Grid height in cells
    #[arg(long, default_value_t = 10)]
    pub(crate) height: usize,

    /// Edge Mode for the neighbors
    #[arg(long, value_enum, ignore_case = true)]
    pub(crate) edge_mode: EdgeModeArg,

    /// Number of steps (generations).
    #[arg(long, default_value_t = 1000)]
    pub(crate) steps: usize,

    /// The delay between steps (in ms)
    #[arg(long, default_value_t = 500)]
    pub(crate) delay: usize,

    /// Detect when the simulation repeats itself (a still life or an oscillator)
    #[arg(long)]
    pub(crate) analyse: bool,

    /// Write the number of live cells of every generation to this CSV file
    #[arg(long)]
    pub(crate) csv: Option<PathBuf>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(extra: &[&str]) -> Result<Args, clap::Error> {
        let mut line = vec!["cellular-automata"];
        line.extend_from_slice(extra);
        Args::try_parse_from(line)
    }

    #[test]
    fn a_minimal_valid_command_line_gets_the_default_values() {
        let args = parse(&["--rule", "life", "--edge-mode", "dead"]).unwrap();
        assert_eq!((args.width, args.height), (10, 10));
        assert_eq!((args.steps, args.delay), (1000, 500));
        assert!(args.path.is_none());
        assert!(!args.analyse);
        assert!(args.csv.is_none());
    }

    #[test]
    fn the_analyse_flag_is_accepted() {
        let args = parse(&["--rule", "life", "--edge-mode", "dead", "--analyse"]).unwrap();
        assert!(args.analyse);
    }

    #[test]
    fn the_csv_option_takes_a_path() {
        let args = parse(&["--rule", "life", "--edge-mode", "dead", "--csv", "out.csv"]).unwrap();
        assert_eq!(args.csv, Some(PathBuf::from("out.csv")));
    }

    #[test]
    fn rule_and_edge_mode_names_ignore_case() {
        assert!(parse(&["--rule", "LIFE", "--edge-mode", "Wrap"]).is_ok());
    }

    #[test]
    fn edge_mode_arguments_map_to_the_library_edge_modes() {
        assert_eq!(EdgeMode::from(EdgeModeArg::Dead), EdgeMode::Dead);
        assert_eq!(EdgeMode::from(EdgeModeArg::Wrap), EdgeMode::Wrap);
    }

    #[test]
    fn invalid_command_lines_are_rejected() {
        let invalid: [&[&str]; 10] = [
            &[],                                                           // nothing at all
            &["--edge-mode", "dead"],                                      // rule missing
            &["--rule", "life"],                                           // edge mode missing
            &["--rule", "nope", "--edge-mode", "dead"],                    // unknown rule
            &["--rule", "life", "--edge-mode", "torus"],                   // unknown edge mode
            &["--rule", "life", "--edge-mode", "dead", "--width", "-3"],   // negative number
            &["--rule", "life", "--edge-mode", "dead", "--height", "ten"], // not a number
            &["--rule", "life", "--edge-mode", "dead", "--steps", "1.5"],  // not an integer
            &["--rule", "life", "--edge-mode", "dead", "--delay"],         // value missing
            &["--rule", "life", "--edge-mode", "dead", "--colour", "red"], // unknown option
        ];
        for line in invalid {
            assert!(parse(line).is_err(), "should be rejected: {line:?}");
        }
    }
}
