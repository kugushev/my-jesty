use crate::app::app_context::AppContext;
use crate::app::game::game_context::GameContext;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::heroes_info::hero_skill::HeroSkill;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::player::Player;
use crate::utils::ThatIsFine;
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::graphics::color::Color;
use pd::graphics::text::{load_font, Font};
use pd::graphics::Graphics;
use pd::menu::SimpleMenuItem;

pub struct Deck {
    cards: Vec<(HeroID, HeroSkill)>,
    cards_view: Vec<SimpleMenuItem<(usize, bool)>>,
    font: Font,
}
impl Default for Deck {
    fn default() -> Self {
        const FONT_PATH: &'static str = "/System/Fonts/Asheville-Sans-14-Bold.pft";
        let font = load_font(FONT_PATH).unwrap();
        Self {
            font,
            cards: Default::default(),
            cards_view: Default::default(),
        }
    }
}

impl Deck {
    // pub fn push(&mut self, hero_id: HeroID, skill: HeroSkill) {
    //     self.cards.push((hero_id, skill));
    // }

    pub(super) fn on_pause(&self, _app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {
        // let graphics = Graphics::Cached();
        // graphics.clear(Color::WHITE);
        //
        // const TEXT_HEIGHT: i32 = 16;
        // let mut y = 20;
        // graphics.set_font(&self.font);
        // for (id, skill) in self.cards.iter().rev() {
        //     let title = format!("{} {}", skill.name(), id.name());
        //     graphics.draw_text(title, 0, y).fine();
        //     y += TEXT_HEIGHT * 2;
        // }
    }

    pub(super) fn update(
        &mut self,
        heroes: &mut Heroes,
        player: &mut Player,
        _app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        // let mut to_delete = vec![];
        // for card in &mut self.cards_view {
        //     if let Some((index, executed)) = card.get_userdata() {
        //         if *executed {
        //             to_delete.push(*index);
        //         }
        //     }
        // }
        // for index in to_delete {
        //     let (id, skill) = self.cards.remove(index);
        //     let hero = heroes.heroes_mut().iter_mut().find(|h| h.id() == id);
        //     if let Some(hero) = hero {
        //         hero.apply(skill);
        //         player.restore_mana(skill);
        //     } else {
        //         println!("No such hero {:?}", id);
        //     }
        // }
        //
        // self.cards_view.clear();
        //
        // let mut index = self.cards.len();
        // for (id, skill) in self.cards.iter().rev() {
        //     if self.cards_view.len() >= 3 {
        //         break;
        //     }
        //
        //     index -= 1;
        //
        //     let title = format!("{} {}", skill.name(), id.name());
        //     let item = SimpleMenuItem::new(
        //         title,
        //         {
        //             Some(|ud| {
        //                 let (id, _) = *ud;
        //                 *ud = (id, true);
        //             })
        //         },
        //         (index, false),
        //     );
        //
        //     match item {
        //         Ok(item) => self.cards_view.push(item),
        //         Err(err) => println!("{:?}", err),
        //     }
        // }
    }
}
