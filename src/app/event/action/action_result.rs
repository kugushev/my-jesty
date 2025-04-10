use crate::app::event::action::consequence::Consequence;
use crate::utils::SimpleRand;
use alloc::vec;
use alloc::vec::Vec;

pub struct ActionResult {
    label: &'static str,
    consequences: Vec<Consequence>,
}

impl ActionResult {
    pub fn success(label: &'static str, rand: &mut SimpleRand) -> Self {
        let consequences = if rand.next_range(0, 2) == 0 {
            vec![
                Consequence::random_positive_tier1(rand),
                Consequence::random_positive_tier1(rand),
            ]
        } else {
            vec![Consequence::random_positive_tier2(rand)]
        };
        Self {
            label,
            consequences,
        }
    }

    pub fn partial_success(label: &'static str, rand: &mut SimpleRand) -> Self {
        let consequences = vec![
            Consequence::random_positive_tier1(rand),
            Consequence::random_negative_tier1(rand),
        ];
        Self {
            label,
            consequences,
        }
    }

    pub fn failure(label: &'static str, rand: &mut SimpleRand) -> Self {
        let consequences = if rand.next_range(0, 2) == 0 {
            vec![
                Consequence::random_negative_tier1(rand),
                Consequence::random_negative_tier1(rand),
            ]
        } else {
            vec![Consequence::random_negative_tier2(rand)]
        };
        Self {
            label,
            consequences,
        }
    }

    pub fn label(&self) -> &'static str {
        self.label
    }

    pub fn consequences(&self) -> &[Consequence] {
        &self.consequences
    }

    pub fn destruct(self) -> (&'static str, Vec<Consequence>) {
        (self.label, self.consequences)
    }
}
