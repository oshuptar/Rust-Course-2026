use crate::core::{cell::Cell, neighbourhood::Neighbourhood, rule::Rule};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LifeCell {
    Alive,
    Dead,
}

impl LifeCell {
    /// Every variant. `random` takes the count from here, so add new variants to this list.
    const ALL: [LifeCell; 2] = [LifeCell::Alive, LifeCell::Dead];
}

impl Cell for LifeCell {
    fn default() -> Self {
        LifeCell::Dead
    }
    fn to_char(&self) -> char {
        match self {
            LifeCell::Alive => '#',
            LifeCell::Dead => '.',
        }
    }
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(LifeCell::Dead),
            '#' => Some(LifeCell::Alive),
            _ => None,
        }
    }
    fn random() -> Self {
        Self::ALL[rand::random_range(0..Self::ALL.len())]
    }
}

pub struct LifeRule;
impl Rule<LifeCell> for LifeRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }
    fn compute(&self, cell: &LifeCell, neighbors: &[LifeCell]) -> LifeCell {
        let alive = LifeRule::count_neighbours_in_state(neighbors, &LifeCell::Alive);
        match (cell, alive) {
            (LifeCell::Dead, 3) => LifeCell::Alive,
            (LifeCell::Alive, 2 | 3) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::error::Error;
    use crate::core::grid::{EdgeMode, Grid};
    use crate::core::rule::Step;

    /// A Moore neighbourhood (8 cells) with `alive` live cells and the rest dead.
    fn neighbours(alive: usize) -> Vec<LifeCell> {
        let mut cells = vec![LifeCell::Alive; alive];
        cells.resize(LifeRule.neighbourhood().neighbors().len(), LifeCell::Dead);
        cells
    }
    #[test]
    fn life_rule_returns_moore_neighbourhood() {
        let life_rule = LifeRule;
        assert_eq!(life_rule.neighbourhood(), Neighbourhood::Moore)
    }
    #[test]
    fn life_follows_the_birth_and_survival_rules() {
        let cases = [
            (LifeCell::Dead, 2, LifeCell::Dead),
            (LifeCell::Dead, 3, LifeCell::Alive),
            (LifeCell::Dead, 4, LifeCell::Dead),
            (LifeCell::Alive, 0, LifeCell::Dead),
            (LifeCell::Alive, 1, LifeCell::Dead),
            (LifeCell::Alive, 2, LifeCell::Alive),
            (LifeCell::Alive, 3, LifeCell::Alive),
            (LifeCell::Alive, 4, LifeCell::Dead),
        ];
        for (state, alive, expected) in cases {
            let next = LifeRule.step(&state, &neighbours(alive)).unwrap();
            assert_eq!(next, expected, "{state:?} with {alive} alive neighbours");
        }
    }

    #[test]
    fn life_rejects_a_wrong_number_of_neighbours() {
        let result = LifeRule.step(&LifeCell::Dead, &[LifeCell::Alive; 4]);
        assert!(matches!(
            result,
            Err(Error::WrongNeighbourCount {
                expected: 8,
                got: 4
            })
        ));
    }

    #[test]
    fn life_cells_convert_to_and_from_characters() {
        assert_eq!(LifeCell::Alive.to_char(), '#');
        assert_eq!(LifeCell::Dead.to_char(), '.');
        assert_eq!(LifeCell::from_char('#'), Some(LifeCell::Alive));
        assert_eq!(LifeCell::from_char('.'), Some(LifeCell::Dead));
        assert_eq!(LifeCell::from_char('x'), None);
    }
    #[test]
    fn the_empty_life_cell_is_dead() {
        assert_eq!(LifeCell::default(), LifeCell::Dead);
    }
    #[test]
    fn blinker_oscillates_with_period_two() {
        let mut grid = Grid::<LifeCell>::new(5, 5, EdgeMode::Dead).unwrap();
        for x in 1..=3 {
            grid.write(x, 2, LifeCell::Alive).unwrap();
        }
        let horizontal = grid.to_string();
        grid.next_generation(&LifeRule).unwrap();
        assert_eq!(grid.to_string(), ".....\n..#..\n..#..\n..#..\n.....");
        grid.next_generation(&LifeRule).unwrap();
        assert_eq!(grid.to_string(), horizontal);
    }

    #[test]
    fn blinker_wraps_around_the_edge_on_a_torus() {
        let mut grid = Grid::<LifeCell>::new(5, 5, EdgeMode::Wrap).unwrap();
        for x in [4, 0, 1] {
            grid.write(x, 2, LifeCell::Alive).unwrap();
        }
        grid.next_generation(&LifeRule).unwrap();
        assert_eq!(grid.to_string(), ".....\n#....\n#....\n#....\n.....");
    }
}
