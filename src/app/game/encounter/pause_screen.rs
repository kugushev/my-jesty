use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::app::game::encounter::main_menu::main_menu_intent::MainMenuIntent;
use pd::menu::{OptionsMenuItem, SimpleMenuItem};

pub struct PauseScreen {
    selector: OptionsMenuItem<()>,
    open: SimpleMenuItem<bool>,
}
const MENUS: [&'static str; 3] = ["Skills", "Heroes", "Battle Log"];

impl Default for PauseScreen {
    fn default() -> Self {
        let selector = OptionsMenuItem::new("menu:", MENUS, None, ()).expect("menu");

        let open = SimpleMenuItem::new(
            "open menu ^",
            {
                Some(|ud| {
                    *ud = true;
                })
            },
            false,
        )
        .expect("open menu");

        Self { selector, open }
    }
}

impl PauseScreen {
    pub(super) fn update(&mut self, enc_ctx: &mut EncounterContext) {
        if self.open.get_userdata().is_some() && *self.open.get_userdata().unwrap() {
            self.open.set_userdata(false);

            let menu = self.selector.selected_option();

            match menu {
                0 => enc_ctx.open_menu(MainMenuIntent::Skills),
                2 => enc_ctx.open_menu(MainMenuIntent::BattleLog),
                _ => {
                    println!("Unable to open menu {menu}");
                }
            }

            return;
        }
    }
}
