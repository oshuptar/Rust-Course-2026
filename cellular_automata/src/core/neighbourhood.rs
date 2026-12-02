#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbourhood {
    Moore,
    VonNeumann,
}
/// Offsets `(dx, dy)` of the 8 Moore neighbours. `x` grows to the right and `y` grows downward.
/// Order: clockwise, starting from the west neighbour:
/// W, NW, N, NE, E, SE, S, SW.
const MOORE: [(isize, isize); 8] = [
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
];
/// Offsets `(dx, dy)` of the 4 von Neumann neighbours. `x` grows to the right and `y` grows downward.
/// Order: clockwise, starting from the west neighbour: W, N, E, S.
const VON_NEUMANN: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];
impl Neighbourhood {
    /// The offsets `(dx, dy)` of the neighbours of a cell, relative to that cell.
    ///
    /// This slice fixes the order in which the neighbours are visited. The grid builds the
    /// slice of neighbour states in the same order, and a `Rule` receives them in the same order.
    /// The order is clockwise, starting from the west neighbour (`x` grows to the right,
    /// `y` grows downward):
    /// - `Moore`: W, NW, N, NE, E, SE, S, SW.
    /// - `VonNeumann`: W, N, E, S.
    pub(crate) fn neighbors(&self) -> &'static [(isize, isize)] {
        match self {
            Self::Moore => &MOORE,
            Self::VonNeumann => &VON_NEUMANN,
        }
    }
}
