#[derive(Copy, Clone)]
pub enum SkillTarget {
    SenderHimself,
    UnderCursorFirstEnemy,
    // UnderCursorRandomEnemy,
    // UnderCursorFirstAlly,
    // UnderCursorRandomAlly,
    UnderCursorAllEnemies,
    // UnderCursorAllAllies,
    AroundHeroFirstEnemy,
    // AroundHeroRandomEnemy,
    // AroundHeroFirstAlly,
    AroundHeroRandomAlly,
    AroundHeroAllEnemies,
    AroundHeroAllAllies,
}