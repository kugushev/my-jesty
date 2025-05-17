use crate::app::app_context::AppContext;
use crate::app::common::v_screen::VScreen;
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::map::Map;
use crate::app::game::game_context::GameContext;

pub struct Player {}

impl Default for Player {
    fn default() -> Self {
        Self {}
    }
}

impl Player {
    pub(super) fn update(
        &mut self,
        _map: &mut Map,
        _cursor: &PlayerCursor,
        _v_screen: &VScreen,
        _app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
        _enc_ctx: &mut EncounterContext,
    ) {
    }
}
