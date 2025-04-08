use crate::app::campaign::mission::Mission;
use crate::app::game::encounter::Encounter;

#[derive(Clone)]
pub enum NextMission {
    Mission,
    Victory,
    GameOver
}