#[derive(Copy, Clone)]
pub enum SkillTarget {
    Hero,
    UnderCursorFirstEnemy,
    UnderCursorRandomEnemy,
    UnderCursorFirstAlly,
    UnderCursorRandomAlly,
    UnderCursorAllEnemies,
    UnderCursorAllAllies,
    AroundHeroFirstEnemy,
    AroundHeroRandomEnemy,
    AroundHeroFirstAlly,
    AroundHeroRandomAlly,
    AroundHeroAllEnemies,
    AroundHeroAllAllies,
}