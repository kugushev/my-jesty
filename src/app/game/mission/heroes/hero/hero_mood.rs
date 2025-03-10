#[derive(Copy, Clone, Debug)]
pub enum HeroMood {
    Normal,
    Cool,
    Searching,
    Love,
    Bad,
    Better,
    Oops,
}

impl HeroMood {
    pub(super) fn as_emoji(&self) -> &'static str {
        match self {
            HeroMood::Normal => "",
            HeroMood::Cool => "😎",
            HeroMood::Searching => "🌐",
            HeroMood::Love => "❤️",
            HeroMood::Bad => "👎",
            HeroMood::Better => "👍",
            HeroMood::Oops => "😬",
        }
    }
}
