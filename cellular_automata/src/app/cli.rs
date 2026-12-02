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
}
