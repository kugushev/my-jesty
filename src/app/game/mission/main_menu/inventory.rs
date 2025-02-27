use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::player_squad::hero::hero_id::HeroID;
use crate::app::game::mission::player_squad::PlayerSquad;

pub(super) struct Inventory {
    hero_id: HeroID,
}

impl Inventory {}

impl Inventory {
    pub(super) fn new(hero_id: HeroID) -> Inventory {
        Self { hero_id }
    }

    pub(super) fn update(
        &mut self,
        _player_squad: &mut PlayerSquad,
        _app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
    }
}
