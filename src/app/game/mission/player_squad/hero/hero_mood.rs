#[derive(Copy, Clone, Debug)]
pub enum HeroMood {
    Normal,
    Love,
    Bad,
    Better,
    Oops,
}

impl HeroMood {
    pub(super) fn as_emoji(&self) -> &'static str {
        match self {
            HeroMood::Normal => "",
            HeroMood::Love => "❤️",
            HeroMood::Bad => "👎",
            HeroMood::Better => "👍",
            HeroMood::Oops => "😬",
        }
    }
}
