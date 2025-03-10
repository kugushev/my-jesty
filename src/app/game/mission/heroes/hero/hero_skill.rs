#[derive(Copy, Clone)]
pub enum HeroSkill {
    Heal,
}

impl HeroSkill {
    pub fn name(&self) -> &'static str {
        match self {
            HeroSkill::Heal => "Heal",
        }
    }
}
