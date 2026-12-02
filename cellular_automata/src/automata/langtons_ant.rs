use crate::core::cell::Cell;
use crate::core::neighbourhood::Neighbourhood;
use crate::core::rule::Rule;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Colour {
    White,
    Black,
}

use std::ops::Not;
impl Not for Colour {
    type Output = Colour;
    fn not(self) -> Colour {
        match self {
            Colour::White => Colour::Black,
            Colour::Black => Colour::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    Left,
    Up,
    Right,
    Down,
}

impl Direction {
    const CLOCKWISE: [Direction; 4] = [
        Direction::Left,
        Direction::Up,
        Direction::Right,
        Direction::Down,
    ];
    pub fn turn_right(self) -> Direction {
        Self::CLOCKWISE[(self as usize + 1) % 4] // A fieldless enum can be cast to an integer with as, which gives each variant its position number
    }
    pub fn turn_left(self) -> Direction {
        Self::CLOCKWISE[(self as usize + 3) % 4]
    }
    pub fn offset(self) -> (isize, isize) {
        match self {
            Direction::Up => (0, -1),
            Direction::Right => (1, 0),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AntCell {
    Plain(Colour),
    WithAnt(Colour, Direction),
}

impl Cell for AntCell {
    fn default() -> Self {
        AntCell::Plain(Colour::White)
    }
    fn to_char(&self) -> char {
        use Colour::{Black, White};
        use Direction::{Down, Left, Right, Up};
        match self {
            AntCell::Plain(White) => '.',
            AntCell::Plain(Black) => '#',
            AntCell::WithAnt(White, Up) => '^',
            AntCell::WithAnt(White, Right) => '>',
            AntCell::WithAnt(White, Down) => 'v',
            AntCell::WithAnt(White, Left) => '<',
            AntCell::WithAnt(Black, Up) => 'U',
            AntCell::WithAnt(Black, Right) => 'R',
            AntCell::WithAnt(Black, Down) => 'D',
            AntCell::WithAnt(Black, Left) => 'L',
        }
    }
    fn from_char(c: char) -> Option<Self> {
        use Colour::{Black, White};
        use Direction::{Down, Left, Right, Up};
        match c {
            '.' => Some(AntCell::Plain(White)),
            '#' => Some(AntCell::Plain(Black)),
            '^' => Some(AntCell::WithAnt(White, Up)),
            '>' => Some(AntCell::WithAnt(White, Right)),
            'v' => Some(AntCell::WithAnt(White, Down)),
            '<' => Some(AntCell::WithAnt(White, Left)),
            'U' => Some(AntCell::WithAnt(Black, Up)),
            'R' => Some(AntCell::WithAnt(Black, Right)),
            'D' => Some(AntCell::WithAnt(Black, Down)),
            'L' => Some(AntCell::WithAnt(Black, Left)),
            _ => None,
        }
    }
    /// About one cell in twenty holds an ant, so the automaton has something to move.
    fn random() -> Self {
        let colour = if rand::random_bool(0.5) {
            Colour::White
        } else {
            Colour::Black
        };
        if rand::random_bool(0.05) {
            AntCell::WithAnt(
                colour,
                Direction::CLOCKWISE[rand::random_range(0..Direction::CLOCKWISE.len())],
            )
        } else {
            AntCell::Plain(colour)
        }
    }
}

fn cross(a: (isize, isize), b: (isize, isize)) -> isize {
    a.0 * b.1 - a.1 * b.0
}

pub struct LangtonsAntRule;
impl LangtonsAntRule {
    /// Finds the ant, among the neighbours of the current cell, that moves onto it
    /// in this generation, and returns the direction that ant will face after its turn.
    ///
    /// A neighbouring ant turns right on a white cell and left on a black one, then steps
    /// one cell forward. It lands here exactly when its new heading points from its cell
    /// to the current cell. This is tested with the sign of the 2D cross product of the
    /// ant's heading and the offset to the neighbour (rows grow downward):
    /// `-1` means the current cell is on the ant's right (it lands if the ant is on white),
    /// and `1` means it is on the left (it lands if the ant is on black). A result of `0`
    /// means the cell is straight ahead or behind, which no ant can reach.
    ///
    /// If several ants would land here, the one from the first neighbour in the slice wins.
    /// Returns `None` if no ant lands on the current cell.
    fn find_first_neighbour_ant_that_lands(&self, neighbours: &[AntCell]) -> Option<Direction> {
        let offsets = self.neighbourhood().neighbors();
        offsets
            .iter()
            .zip(neighbours)
            .find_map(|(offset, neighbour)| match neighbour {
                AntCell::Plain(_) => None,
                AntCell::WithAnt(color, direction) => {
                    let x = direction.offset();
                    let y = offset;
                    match (cross(x, *y), color) {
                        (-1, Colour::White) => Some(direction.turn_right()),
                        (1, Colour::Black) => Some(direction.turn_left()),
                        _ => None,
                    }
                }
            })
    }
}

impl Rule<AntCell> for LangtonsAntRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }
    fn compute(&self, cell: &AntCell, neighbours: &[AntCell]) -> AntCell {
        let arriving = self.find_first_neighbour_ant_that_lands(neighbours);
        match (cell, arriving) {
            (AntCell::Plain(colour), None) => AntCell::Plain(*colour),
            (AntCell::Plain(colour), Some(heading)) => AntCell::WithAnt(*colour, heading),
            (AntCell::WithAnt(colour, _), None) => AntCell::Plain(!*colour),
            (AntCell::WithAnt(colour, _), Some(heading)) => AntCell::WithAnt(!*colour, heading),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        error::Error,
        grid::{EdgeMode, Grid},
        rule::Step,
    };
    use Colour::{Black, White};
    use Direction::{Down, Left, Right, Up};

    /// The neighbour slice for the current cell, with the given cells placed at the given
    /// offsets (from the current cell) and plain white cells everywhere else.
    fn surround(placed: &[((isize, isize), AntCell)]) -> Vec<AntCell> {
        let offsets = LangtonsAntRule.neighbourhood().neighbors();
        offsets
            .iter()
            .map(|o| {
                placed
                    .iter()
                    .find(|(p, _)| p == o)
                    .map_or(AntCell::default(), |(_, c)| *c)
            })
            .collect()
    }
    fn index_of(offset: (isize, isize)) -> usize {
        let offsets = LangtonsAntRule.neighbourhood().neighbors();
        offsets.iter().position(|o| *o == offset).unwrap()
    }
    fn grid_with(edge: EdgeMode, ants: &[(usize, usize, AntCell)]) -> Grid<AntCell> {
        let mut grid = Grid::<AntCell>::new(5, 5, edge).unwrap();
        for (x, y, cell) in ants {
            grid.write(*x, *y, *cell).unwrap();
        }
        grid
    }
    #[test]
    fn ant_cells_convert_to_and_from_characters() {
        let symbols = [
            ('.', AntCell::Plain(White)),
            ('#', AntCell::Plain(Black)),
            ('^', AntCell::WithAnt(White, Up)),
            ('>', AntCell::WithAnt(White, Right)),
            ('v', AntCell::WithAnt(White, Down)),
            ('<', AntCell::WithAnt(White, Left)),
            ('U', AntCell::WithAnt(Black, Up)),
            ('R', AntCell::WithAnt(Black, Right)),
            ('D', AntCell::WithAnt(Black, Down)),
            ('L', AntCell::WithAnt(Black, Left)),
        ];
        for (c, cell) in symbols {
            assert_eq!(AntCell::from_char(c), Some(cell));
            assert_eq!(cell.to_char(), c);
        }
    }
    #[test]
    fn unknown_ant_symbols_are_rejected() {
        assert_eq!(AntCell::from_char('x'), None);
    }
    #[test]
    fn the_empty_ant_cell_is_a_white_square_without_an_ant() {
        assert_eq!(AntCell::default(), AntCell::Plain(White));
    }
    #[test]
    fn not_toggles_the_colour() {
        assert_eq!(!White, Black);
        assert_eq!(!Black, White);
    }
    #[test]
    fn turning_right_goes_clockwise() {
        assert_eq!(Up.turn_right(), Right);
        assert_eq!(Right.turn_right(), Down);
        assert_eq!(Down.turn_right(), Left);
        assert_eq!(Left.turn_right(), Up);
    }
    #[test]
    fn turning_left_undoes_turning_right() {
        for start in [Up, Right, Down, Left] {
            assert_eq!(start.turn_right().turn_left(), start);
        }
    }
    #[test]
    fn offsets_point_in_the_expected_directions() {
        assert_eq!(Up.offset(), (0, -1));
        assert_eq!(Right.offset(), (1, 0));
        assert_eq!(Down.offset(), (0, 1));
        assert_eq!(Left.offset(), (-1, 0));
    }
    #[test]
    fn turning_twice_reverses_the_offset() {
        for direction in [Up, Right, Down, Left] {
            let (dx, dy) = direction.offset();
            assert_eq!(direction.turn_right().turn_right().offset(), (-dx, -dy));
        }
    }
    #[test]
    fn cross_product_is_positive_clockwise_on_screen() {
        assert_eq!(cross((0, -1), (1, 0)), 1);
        assert_eq!(cross((0, -1), (-1, 0)), -1);
        assert_eq!(cross((0, -1), (0, 1)), 0);
    }
    #[test]
    fn langtons_ant_uses_the_von_neumann_neighbourhood() {
        assert_eq!(LangtonsAntRule.neighbourhood(), Neighbourhood::VonNeumann);
    }
    #[test]
    fn ant_on_white_turns_right_and_lands_on_the_cell_in_front() {
        // The ant on the left faces up, turns right, and steps onto the current cell.
        let neighbours = surround(&[((-1, 0), AntCell::WithAnt(White, Up))]);
        let next = LangtonsAntRule.compute(&AntCell::Plain(Black), &neighbours);
        assert_eq!(next, AntCell::WithAnt(Black, Right));
    }
    #[test]
    fn ant_on_black_turns_left_and_lands_on_the_cell_in_front() {
        let neighbours = surround(&[((-1, 0), AntCell::WithAnt(Black, Down))]);
        let next = LangtonsAntRule.compute(&AntCell::Plain(White), &neighbours);
        assert_eq!(next, AntCell::WithAnt(White, Right));
    }
    #[test]
    fn ant_that_turns_away_does_not_land() {
        let neighbours = surround(&[((-1, 0), AntCell::WithAnt(White, Right))]);
        let next = LangtonsAntRule.compute(&AntCell::Plain(White), &neighbours);
        assert_eq!(next, AntCell::Plain(White));
    }
    #[test]
    fn ant_leaves_its_cell_and_flips_the_colour() {
        let none = surround(&[]);
        assert_eq!(
            LangtonsAntRule.compute(&AntCell::WithAnt(White, Up), &none),
            AntCell::Plain(Black)
        );
        assert_eq!(
            LangtonsAntRule.compute(&AntCell::WithAnt(Black, Left), &none),
            AntCell::Plain(White)
        );
    }
    #[test]
    fn a_leaving_ant_and_an_arriving_ant_meet_on_the_flipped_colour() {
        let neighbours = surround(&[((-1, 0), AntCell::WithAnt(White, Up))]);
        let next = LangtonsAntRule.compute(&AntCell::WithAnt(White, Up), &neighbours);
        assert_eq!(next, AntCell::WithAnt(Black, Right));
    }
    #[test]
    fn when_two_ants_land_on_one_cell_the_first_neighbour_wins() {
        let from_left = ((-1, 0), AntCell::WithAnt(White, Up)); // arrives facing right
        let from_right = ((1, 0), AntCell::WithAnt(White, Down)); // arrives facing left
        let neighbours = surround(&[from_left, from_right]);
        let next = LangtonsAntRule.compute(&AntCell::default(), &neighbours);
        let winner = if index_of((-1, 0)) < index_of((1, 0)) {
            Right
        } else {
            Left
        };
        assert_eq!(next, AntCell::WithAnt(White, winner));
    }

    #[test]
    fn langtons_ant_rejects_a_wrong_number_of_neighbours() {
        let result = LangtonsAntRule.step(&AntCell::default(), &[AntCell::default(); 8]);
        assert!(matches!(
            result,
            Err(Error::WrongNeighbourCount {
                expected: 4,
                got: 8
            })
        ));
    }
    #[test]
    fn the_ant_takes_its_first_two_steps() {
        let mut grid = grid_with(EdgeMode::Dead, &[(2, 2, AntCell::WithAnt(White, Up))]);
        grid.next_generation(&LangtonsAntRule).unwrap();
        assert_eq!(grid.to_string(), ".....\n.....\n..#>.\n.....\n.....");
        grid.next_generation(&LangtonsAntRule).unwrap();
        assert_eq!(grid.to_string(), ".....\n.....\n..##.\n...v.\n.....");
    }
    #[test]
    fn an_ant_leaving_a_dead_grid_disappears() {
        let mut grid = grid_with(EdgeMode::Dead, &[(4, 2, AntCell::WithAnt(White, Up))]);
        grid.next_generation(&LangtonsAntRule).unwrap();
        assert_eq!(grid.to_string(), ".....\n.....\n....#\n.....\n.....");
    }

    #[test]
    fn an_ant_leaving_a_wrapped_grid_reappears_on_the_other_side() {
        let mut grid = grid_with(EdgeMode::Wrap, &[(4, 2, AntCell::WithAnt(White, Up))]);
        grid.next_generation(&LangtonsAntRule).unwrap();
        assert_eq!(grid.to_string(), ".....\n.....\n>...#\n.....\n.....");
    }
}
