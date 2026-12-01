use clap::{Parser, ValueEnum};
use project1::EdgeMode;
use std::path::PathBuf;

#[derive(Clone, Copy, ValueEnum)]
enum RuleName {
    Life,
    BrainsBrain,
    LangtonsAnt,
}

// The edge mode has to be mirrored, to add the support for clap
#[derive(Clone, Copy, ValueEnum)]
pub enum EdgeModeArg {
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

#[derive(Parser)]
pub(crate) struct Args {
    /// Which automaton to run
    #[arg(long, value_enum, ignore_case = true)]
    rule: RuleName,

    /// Pattern file; the grid is filled randomly if omitted
    #[arg(long)]
    path: PathBuf,

    /// Grid width in cells
    #[arg(long, default_value_t = 10)]
    width: usize,

    /// Grid height in cells
    #[arg(long, default_value_t = 10)]
    height: usize,

    /// Edge Mode for the neighbors
    #[arg(long, value_enum, ignore_case = true)]
    edge_mode: EdgeModeArg,

    /// Number of steps (generations).
    #[arg(long, default_value_t = 1000)]
    steps: usize,

    /// The delay between steps (in ms)
    #[arg(long, default_value_t = 50)]
    delay: usize,
}
