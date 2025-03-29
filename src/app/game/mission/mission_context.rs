use crate::app::game::mission::main_menu::main_menu_intent::MainMenuIntent;

#[derive(Default)]
pub struct MissionContext {
    main_menu_intent: Option<MainMenuIntent>,
}

impl MissionContext {
    pub fn open_menu(&mut self, intent: MainMenuIntent) {
        self.main_menu_intent = Some(intent);
    }

    pub(super) fn take_main_menu_intent(&mut self) -> Option<MainMenuIntent> {
        self.main_menu_intent.take()
    }
}
