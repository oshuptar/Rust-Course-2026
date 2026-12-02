use crate::core::{cell::Cell, neighbourhood::Neighbourhood, rule::Rule};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BrainCell {
    Off,
    On,
    Dying,
}

impl BrainCell {
    /// Every variant. `random` takes the count from here, so add new variants to this list.
    const ALL: [BrainCell; 3] = [BrainCell::Off, BrainCell::On, BrainCell::Dying];
}

impl Cell for BrainCell {
    fn default() -> Self {
        BrainCell::Off
    }
    fn to_char(&self) -> char {
        match self {
            BrainCell::Off => '.',
            BrainCell::On => '#',
            BrainCell::Dying => 'o',
        }
    }
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(BrainCell::Off),
            '#' => Some(BrainCell::On),
            'o' => Some(BrainCell::Dying),
            _ => None,
        }
    }
    fn random() -> Self {
        Self::ALL[rand::random_range(0..Self::ALL.len())]
    }
}

pub struct BriansBrainRule;
impl Rule<BrainCell> for BriansBrainRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    /// Only `On` neighbours count; `Dying` ones are ignored.
    fn compute(&self, cell: &BrainCell, neighbours: &[BrainCell]) -> BrainCell {
        let on = Self::count_neighbours_in_state(neighbours, &BrainCell::On);
        match (cell, on) {
            (BrainCell::Off, 2) => BrainCell::On,
            (BrainCell::Off, _) => BrainCell::Off,
            (BrainCell::On, _) => BrainCell::Dying,
            (BrainCell::Dying, _) => BrainCell::Off,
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

    /// A Moore neighbourhood with `on` live cells, `dying` dying cells and the rest off.
    fn neighbours(on: usize, dying: usize) -> Vec<BrainCell> {
        let mut cells = vec![BrainCell::On; on];
        cells.extend(vec![BrainCell::Dying; dying]);
        cells.resize(
            BriansBrainRule.neighbourhood().neighbors().len(),
            BrainCell::Off,
        );
        cells
    }
    #[test]
    fn brians_brain_uses_the_moore_neighbourhood() {
        assert_eq!(BriansBrainRule.neighbourhood(), Neighbourhood::Moore);
    }
    #[test]
    fn brians_brain_follows_the_transition_rules() {
        use BrainCell::{Dying, Off, On};
        let cases = [
            (Off, 0, 0, Off),
            (Off, 1, 0, Off),
            (Off, 2, 0, On),
            (Off, 3, 0, Off),
            (On, 0, 0, Dying),
            (On, 5, 0, Dying),
            (Dying, 0, 0, Off),
            (Dying, 2, 0, Off),
        ];
        for (state, on, dying, expected) in cases {
            let next = BriansBrainRule
                .step(&state, &neighbours(on, dying))
                .unwrap();
            assert_eq!(next, expected, "{state:?} with {on} on, {dying} dying");
        }
    }
    #[test]
    fn dying_neighbours_do_not_count_as_on() {
        let only_dying = neighbours(0, 4);
        let two_on_and_dying = neighbours(2, 3);
        assert_eq!(
            BriansBrainRule.step(&BrainCell::Off, &only_dying).unwrap(),
            BrainCell::Off
        );
        assert_eq!(
            BriansBrainRule
                .step(&BrainCell::Off, &two_on_and_dying)
                .unwrap(),
            BrainCell::On
        );
    }
    #[test]
    fn brians_brain_rejects_a_wrong_number_of_neighbours() {
        let result = BriansBrainRule.step(&BrainCell::Off, &[BrainCell::On; 4]);
        assert!(matches!(
            result,
            Err(Error::WrongNeighbourCount {
                expected: 8,
                got: 4
            })
        ));
    }
    #[test]
    fn brain_cells_convert_to_and_from_characters() {
        for (c, cell) in [
            ('.', BrainCell::Off),
            ('#', BrainCell::On),
            ('o', BrainCell::Dying),
        ] {
            assert_eq!(BrainCell::from_char(c), Some(cell));
            assert_eq!(cell.to_char(), c);
        }
        assert_eq!(BrainCell::from_char('x'), None);
    }
    #[test]
    fn the_empty_brain_cell_is_off() {
        assert_eq!(BrainCell::default(), BrainCell::Off);
    }
    #[test]
    fn two_neighbouring_cells_spawn_four_and_start_dying() {
        let mut grid = Grid::<BrainCell>::new(5, 5, EdgeMode::Dead).unwrap();
        grid.write(1, 2, BrainCell::On).unwrap();
        grid.write(2, 2, BrainCell::On).unwrap();
        grid.next_generation(&BriansBrainRule).unwrap();
        assert_eq!(grid.to_string(), ".....\n.##..\n.oo..\n.##..\n.....");
    }
}
