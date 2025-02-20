use crate::app::game::game_context::GameContext;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct HeroID(i32);

impl HeroID {
    pub fn new(game_ctx: &mut GameContext) -> Self {
        let id = game_ctx.next_id();
        Self(id)
    }
}
