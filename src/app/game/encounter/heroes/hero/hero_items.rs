use crate::app::app_context::AppContext;
use crate::app::game::core::character::Character;
use crate::app::game::game_context::GameContext;

#[derive(Default)]
pub struct HeroItems {
    hp_potions: i32,
}

pub const AUTO_HEAL_THRESHOLD: f32 = 0.3;

impl HeroItems {
    pub(super) fn update(
        &mut self,
        character: &mut Character,
        _app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        if self.hp_potions <= 0 {
            return;
        }

        let state = character.state_mut();
        let max_hp = state.max_hp();
        let hp_left = state.hp() as f32 / max_hp as f32;
        if hp_left <= AUTO_HEAL_THRESHOLD {
            self.hp_potions -= 1;
            state.heal(max_hp)
        }
    }

    pub fn add_hp_potion(&mut self) {
        self.hp_potions += 1;
    }

    pub fn hp_potions(&self) -> i32 {
        self.hp_potions
    }
}
