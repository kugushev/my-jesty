use crate::app::app_context::AppContext;
use crate::app::game::encounter::cursor::PlayerCursor;
use crate::app::game::encounter::drops::Drops;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::enemies::Enemies;
use crate::app::game::encounter::event_qte::EventsQte;
use crate::app::game::encounter::events_view::EventsView;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use crate::app::game::game_context::GameContext;
use crate::app::hardcode::temp_qte::temp_qte;

pub(super) fn execute_presence(
    cursor: &PlayerCursor,
    heroes: &Heroes,
    enemies: &Enemies,
    events: &EventsView,
    qte: &mut EventsQte,
    drops: &mut Drops,
    app_ctx: &mut AppContext,
    game_ctx: &mut GameContext,
    enc_ctx: &mut EncounterContext,
) {
    for (position, zone) in qte.visible_events() {
        const QTE_ICON_SIZE: f32 = 64.0;
        if cursor.hit_test_ex(position, QTE_ICON_SIZE) {
            let event = temp_qte(app_ctx.random());
            enc_ctx.open_menu(MainMenuIntent::Event(event.clone(), zone));
            return;
        }
    }

    for (position, zone) in events.visible_events() {
        if cursor.hit_test(position) {
            let event = game_ctx
                .missions_tracker()
                .current()
                .get_random_event(app_ctx.random());
            if let Some(event) = event {
                enc_ctx.open_menu(MainMenuIntent::Event(event.clone(), zone));
                return;
            }
        }
    }

    if (drops.try_loot(cursor, app_ctx, game_ctx, enc_ctx)) {
        return;
    }

    if let Some(hero) = cursor.hit_test_heroes(heroes) {
        enc_ctx.open_menu(MainMenuIntent::HeroInfo(
            hero.id(),
            hero.character().state().snapshot(),
            hero.character().stats_snapshot(),
        ));
        return;
    }

    if let Some(enemy) = cursor.hit_test_enemies(enemies) {
        enc_ctx.open_menu(MainMenuIntent::EnemyInfo(
            enemy.character().state().snapshot(),
            enemy.character().stats_snapshot(),
        ));
        return;
    }

    // open zone info
    let zone_id = cursor.zone_under();
    let location_name = enc_ctx
        .locations()
        .locations
        .get(zone_id.location_idx() as usize);
    if let Some(location) = location_name {
        enc_ctx.open_menu(MainMenuIntent::ZoneInfo(zone_id, location.clone()));
    } else {
        println!("Unable to find location for zone {:?}", zone_id)
    }
}
