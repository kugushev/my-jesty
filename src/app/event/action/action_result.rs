use crate::app::event::action::consequence::Consequence;
use crate::app::hardcode::temp_qte::{LUCKY_STRIKE_PS, LUCKY_STRIKE_S};
use crate::utils::SimpleRand;
use alloc::vec;
use alloc::vec::Vec;

pub struct ActionResult {
    label: &'static str,
    consequences: Vec<Consequence>,
}

impl ActionResult {
    pub fn success(label: &'static str, rand: &mut SimpleRand) -> Self {
        let mut consequences = if rand.toss_coin() {
            vec![
                Consequence::random_positive_tier1(rand),
                Consequence::random_positive_tier1(rand),
            ]
        } else {
            vec![Consequence::random_positive_tier2(rand)]
        };

        if label == LUCKY_STRIKE_S {
            consequences = vec![Consequence::random_battle(rand)];
        }
        Self {
            label,
            consequences,
        }
    }

    pub fn partial_success(label: &'static str, rand: &mut SimpleRand) -> Self {
        let mut consequences = vec![
            Consequence::random_positive_tier1(rand),
            Consequence::random_negative_tier1(rand),
        ];

        if label == LUCKY_STRIKE_PS {
            consequences = vec![
                Consequence::random_battle(rand),
                Consequence::random_negative_tier1(rand),
            ];
        }
        Self {
            label,
            consequences,
        }
    }

    pub fn failure(label: &'static str, rand: &mut SimpleRand) -> Self {
        let consequences = if rand.toss_coin() {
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
