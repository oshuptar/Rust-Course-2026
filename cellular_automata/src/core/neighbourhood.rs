#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbourhood {
    Moore,
    VonNeumann,
}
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
const VON_NEUMANN: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];
impl Neighbourhood {
    pub(crate) fn neighbors(&self) -> &'static [(isize, isize)] {
        match self {
            Self::Moore => &MOORE,
            Self::VonNeumann => &VON_NEUMANN,
        }
    }
}
