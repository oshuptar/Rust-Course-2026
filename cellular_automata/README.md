# Cellular automata

A generic framework for cellular automata, and a terminal application that runs it.
The framework is generic over the cell type and over the rule.
Three automata are included: Conway's Game of Life, Brian's Brain and Langton's ant.

## Usage

```
cargo run -- --rule <life|brains-brain|langtons-ant> --edge-mode <dead|wrap> [options]
```

Write `--` after `cargo run`. Options before it go to cargo, not to the program.

| Option                | Meaning                                                                | Default  |
|-----------------------|------------------------------------------------------------------------|----------|
| `--rule`              | Which automaton to run                                                 | required |
| `--edge-mode`         | `dead`: cells outside the grid are empty. `wrap`: the grid is a torus. | required |
| `--path`              | Pattern file. Without it, the grid is filled randomly.                 | none     |
| `--width`, `--height` | Grid size in cells                                                     | 10, 10   |
| `--steps`             | Number of generations                                                  | 1000     |
| `--delay`             | Delay between frames, in ms                                            | 500      |

Example: `cargo run -- --rule life --edge-mode wrap --width 30 --height 15 --delay 100`

To see the usage of the application, run `cargo run -- --help`.

### Sample patterns

The `patterns/` folder contains sample pattern files:

| File                  | Rule           |
|-----------------------|----------------|
| `life_blinker.txt`    | `life`         |
| `life_glider.txt`     | `life`         |
| `life_gosper_gun.txt` | `life`         |
| `brain_block.txt`     | `brains-brain` |
| `ant_single.txt`      | `langtons-ant` |

Example: `cargo run -- --rule life --edge-mode dead --path patterns/life_glider.txt`

## Project structure

The project is a library (`src/lib.rs`) and an application (`src/main.rs`).
The application only parses arguments, runs the main loop and prints to the terminal.
The library contains everything else.

```
src/
├── lib.rs                  library root: declares the modules, re-exports the public API
├── parser.rs               text -> Pattern (the pattern file format)
├── core/                   the generic framework
│   ├── cell.rs             trait Cell
│   ├── neighbourhood.rs    enum Neighbourhood (Moore, VonNeumann) and the neighbour order
│   ├── rule.rs             trait Rule, and trait Step (checks the neighbour count)
│   ├── grid.rs             Grid<C>, EdgeMode, Display, pasting, one generation
│   ├── simulation.rs       Simulation<C, R>: grid + rule + generation counter
│   ├── error.rs            enum Error (thiserror)
│   └── test_utils.rs       cell and rules used only by tests
├── automata/               the three rule sets, each with its own cell type
│   ├── life.rs             LifeCell, LifeRule
│   ├── brians_brain.rs     BrainCell, BriansBrainRule
│   └── langtons_ant.rs     AntCell (Colour, Direction), LangtonsAntRule
├── main.rs                 argument handling, main loop, error printing, exit code
└── app/                    application-only modules
    ├── cli.rs              command line arguments (clap)
    ├── loader.rs           reads a pattern file from disk
    └── render.rs           clears the terminal, prints the grid and the step number
```

Data flow: `cli` -> `loader` + `parser` -> `Grid` -> `Simulation` -> `render`.

### Order in which neighbours are visited

`Neighbourhood::neighbors()` returns the offsets `(dx, dy)` of the neighbours.
`x` grows to the right and `y` grows downward.
The order is clockwise, starting from the west neighbour:

```
Moore (8):          von Neumann (4):

 2  3  4                 2
 1  .  5              1  .  3
 8  7  6                 4

1=W 2=NW 3=N 4=NE   1=W 2=N 3=E 4=S
5=E 6=SE 7=S 8=SW
```

The grid builds the neighbour states in this order (`Grid::neighbors_of`).
`Rule::compute(cell, neighbours)` receives them in this order: `neighbours[i]` is the neighbour at the offset
`neighbors()[i]`.
A neighbour outside the grid keeps its place in the slice.
In `Dead` mode its state is `C::default()`. In `Wrap` mode it is the cell on the opposite edge.
The same order is documented in the code: `neighbourhood.rs`, `rule.rs` and `grid.rs`.

## Pattern files

Each line is a row. Each character is a cell. Both `\n` and `\r\n` line ends work, and so does a final line end.
The pattern is placed in the centre of the grid.

| Rule          | Symbols                                                                                                  |
|---------------|----------------------------------------------------------------------------------------------------------|
| Life          | `.` dead, `#` alive                                                                                      |
| Brian's Brain | `.` off, `#` on, `o` dying                                                                               |
| Langton's ant | `.` white, `#` black, `^` `>` `v` `<` ant on white (up, right, down, left), `U` `R` `D` `L` ant on black |

## Functionality not described in the task

- **Neighbour count check.** The trait `Step` wraps `Rule::compute`. It returns `Error::WrongNeighbourCount` if the
  number of neighbours does not match the neighbourhood.
- **Ant on a black cell.** It is written as `U`, `R`, `D`, `L` (the task leaves this symbol to us).
- **Testable output.** `render` and `run` take any `io::Write`. Tests pass a `Vec<u8>` instead of the terminal. The
  frame is flushed before the delay.
- **Patterns that are too large** give an error and are not cropped.

## Favourite module

`automata/langtons_ant.rs`. A cell cannot move the ant, so each cell has to find out whether a neighbouring ant lands on
it. The code does this with the sign of the 2D cross product of the ant's heading and the offset to the neighbour. This
replaces a table of directions with one line of arithmetic, and the rule still fits the "each cell reads only its
neighbours" model.

## Tests

`cargo test` runs the tests. They cover the grid, the simulation, the rules, the parser, the loader, the errors, the
neighbourhood, the rendering and
the application, including each automaton and both edge modes.

