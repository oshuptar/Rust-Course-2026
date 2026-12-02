mod app;
use app::cli::{Args, RuleName};
use app::loader::load_pattern;
use clap::Parser;
use project1::{
    AntCell, BrainCell, BriansBrainRule, Cell, Error, Grid, LangtonsAntRule, LifeCell, LifeRule,
    Rule, Simulation,
};

/// The cell type is fixed by the rule, so the rule picks the generic parameters.
fn run_with<C: Cell, R: Rule<C>>(rule: R, args: &Args) -> Result<(), Error> {
    let pattern = load_pattern::<C>(&args.path)?;
    let mut grid = Grid::<C>::new(args.width, args.height, args.edge_mode.into())?;
    let pattern_grid = Grid::from_pattern(pattern, args.edge_mode.into())?;
    grid.paste_centered(&pattern_grid)?;
    let mut simulation = Simulation::new(rule, grid);
    for _ in 0..args.steps {
        simulation.run_generation()?;
    }
    Ok(())
}

fn run(args: &Args) -> Result<(), Error> {
    match args.rule {
        RuleName::Life => run_with::<LifeCell, _>(LifeRule, args),
        RuleName::BrainsBrain => run_with::<BrainCell, _>(BriansBrainRule, args),
        RuleName::LangtonsAnt => run_with::<AntCell, _>(LangtonsAntRule, args),
    }
}

fn main() {
    if let Err(error) = run(&Args::parse()) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
