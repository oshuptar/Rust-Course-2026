use crate::core::cell::Cell;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Colour {
    White,
    Black,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    Up,
    Right,
    Left,
    Down,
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
}
