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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moore_has_eight_neighbours_and_von_neumann_has_four() {
        assert_eq!(Neighbourhood::Moore.neighbors().len(), 8);
        assert_eq!(Neighbourhood::VonNeumann.neighbors().len(), 4);
    }

    #[test]
    fn no_neighbourhood_contains_the_cell_itself() {
        for neighbourhood in [Neighbourhood::Moore, Neighbourhood::VonNeumann] {
            assert!(!neighbourhood.neighbors().contains(&(0, 0)));
        }
    }

    #[test]
    fn the_offsets_are_unique_and_at_distance_one() {
        for neighbourhood in [Neighbourhood::Moore, Neighbourhood::VonNeumann] {
            let offsets = neighbourhood.neighbors();
            for (i, (dx, dy)) in offsets.iter().enumerate() {
                assert!(dx.abs() <= 1 && dy.abs() <= 1);
                assert!(!offsets[i + 1..].contains(&(*dx, *dy)));
            }
        }
    }

    #[test]
    fn moore_order_is_clockwise_from_the_west() {
        // W, NW, N, NE, E, SE, S, SW (x grows right, y grows down)
        let expected = [
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
        ];
        assert_eq!(Neighbourhood::Moore.neighbors(), &expected);
    }

    #[test]
    fn von_neumann_order_is_clockwise_from_the_west() {
        let expected = [(-1, 0), (0, -1), (1, 0), (0, 1)]; // W, N, E, S
        assert_eq!(Neighbourhood::VonNeumann.neighbors(), &expected);
    }
}
