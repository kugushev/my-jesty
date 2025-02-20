use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::mission_context::MissionContext;
use crate::app::game::mission::player_squad::PlayerSquad;

#[derive(Default)]
pub(super) struct PlayerCursor {}

impl PlayerCursor {
    pub(crate) fn update(
        &mut self,
        player_squad: &PlayerSquad,
        enemies: &Enemies,
        mission_ctx: &mut MissionContext,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
       
    }
}
