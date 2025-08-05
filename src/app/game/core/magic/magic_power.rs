use crate::app::game::core::magic::spell_difficulty::SpellDifficulty;
use crate::utils::SimpleRand;

pub struct MagicPower(i32);

impl Default for MagicPower {
    fn default() -> MagicPower {
        MagicPower(1)
    }
}

impl MagicPower {
    pub fn new(power: i32) -> Self {
        Self(power)
    }

    pub fn get(&self) -> i32 {
        self.0
    }

    pub fn increment(&mut self) {
        self.0 += 1
    }

    pub fn roll(&self, difficulty: &SpellDifficulty, rand: &mut SimpleRand) -> bool {
        let mut result = 0;
        let rolls = self.get();

        // todo: show rolls on UI
        for _ in 0..rolls {
            let roll = rand.toss_coin();
            println!("Magic Power roll {roll}");
            result += if roll { 1 } else { 0 };
        }

        difficulty.required_power() <= result
    }
}
