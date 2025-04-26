use crate::app::common::ui::LineGen;
use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::heroes_info::hero_info::HeroInfo;
use crate::utils::SimpleRand;
use alloc::ffi::NulError;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::{format, vec};
use pd::graphics::api::Cache;
use pd::graphics::Graphics;
use CharacterClass::*;

pub mod hero_id;
pub mod hero_info;
pub mod hero_skill;

#[derive(Clone)]
pub struct HeroesInfo {
    heroes: Vec<HeroInfo>,
}

impl HeroesInfo {
    pub fn generate(random: &mut SimpleRand) -> Self {
        let mut heroes = vec![];

        heroes.push(HeroInfo::gen(HeroID::new("Grunty"), Warrior, random));
        heroes.push(HeroInfo::gen(HeroID::new("Knife"), Rogue, random));
        heroes.push(HeroInfo::gen(HeroID::new("Spelly"), Mage, random));
        heroes.push(HeroInfo::gen(HeroID::new("Pike"), Militia, random));

        Self::new(heroes)
    }

    pub fn new(heroes: Vec<HeroInfo>) -> Self {
        Self { heroes }
    }

    pub fn heroes(&self) -> &[HeroInfo] {
        self.heroes.as_slice()
    }

    pub fn draw_ui(&self, gfx: &mut Graphics<Cache>, x: i32, y: i32) -> Result<(), NulError> {
        let mut line_gen = LineGen::new(y);
        gfx.draw_text("HEROES", x, line_gen.next())?;
        line_gen.next();
        for hero in &self.heroes {
            gfx.draw_text(hero.id().name(), x, line_gen.next())?;
            let info = format!(" {} lvl:{}", hero.class().to_string(), hero.stats().level.value());
            gfx.draw_text(info, x, line_gen.next())?;
        }

        Ok(())
    }
}
