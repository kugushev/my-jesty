use crate::app::campaign::{Campaign, CampaignMission, CampaignMissionSpec, CampaignMissionZone};
use crate::app::event::action::attribute_check::AttributeCheck;
use crate::app::event::action::attribute_check_result::AttributeCheckResult;
use crate::app::event::action::attribute_requirements::{AttributeRequirements, RollRequirements};
use crate::app::event::action::consequence::Consequence;
use crate::app::event::action::executor::Executor;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::common::character::character_stats::CharacterStatsEnum;
use crate::app::game::mission::map::zone::zone_level::ZoneLevel::*;
use alloc::vec;
use CharacterStatsEnum::*;
use Consequence::*;

pub fn green_invaders() -> Campaign {
    Campaign {
        name: "Green Invaders",
        description: DESCRIPTION,
        ending: ENDING,
        missions: vec![mission1(), mission2(), mission3()],
    }
}

fn mission1() -> CampaignMission {
    let events = vec![
        Event::new(
            "Goblin Ambush".into(),
            "Your scouts report goblins hiding in the trees, waiting for the perfect moment to strike.".into(),
            vec![
                Action::new(
                    "Charge into the ambush!".into(),
                    Executor::Simple("Heroes take damage, but goblins are eliminated.", vec![DamageToAll(5)]),
                ),
                Action::new(
                    "Flank around and attack first.".into(),
                    Executor::AttributeCheck(AttributeCheck::new(
                        AttributeRequirements::ZERO
                            .also(|s| s.agl = Some(RollRequirements::new(6, 2))),
                        AttributeCheckResult::new(
                            "Enemies defeated before they react.".into(),
                            vec![LvlUpToHero(1)],
                        ),
                        AttributeCheckResult::new(
                            "Some goblins escape.".into(),
                            vec![BonusToHeroAttribute(AGL, 1), EnemiesSpawn(1)],
                        ),
                        AttributeCheckResult::new(
                            "Goblins spot you and counterattack.".into(),
                            vec![DamageToAll(10)],
                        ),
                    )),
                ),
                Action::new(
                    "Send a single hero as bait.".into(),
                    Executor::AttributeCheck(AttributeCheck::new(
                        AttributeRequirements::ZERO
                            .also(|s| s.lck = Some(RollRequirements::new(5, 2))),
                        AttributeCheckResult::new(
                            "Ambush neutralized with no harm.".into(),
                            vec![LvlUpToHero(1)],
                        ),
                        AttributeCheckResult::new(
                            "Goblins notice the trick late.".into(),
                            vec![PotionsToHero(1), EnemiesSpawn(1)],
                        ),
                        AttributeCheckResult::new(
                            "Hero caught off guard.".into(),
                            vec![DamageToHero(20)],
                        ),
                    )),
                ),
                Action::new(
                    "Retreat and avoid confrontation.".into(),
                    Executor::Simple("Leave it behind. No risk, but no reward.", vec![]),
                ),
            ],
        ),
        Event::new(
            "Trapped Supply Wagon".into(),
            "A supply wagon with valuable resources is stuck in a ravine.".into(),
            vec![
                Action::new(
                    "Try to push the wagon free.".into(),
                    Executor::AttributeCheck(AttributeCheck::new(
                        AttributeRequirements::ZERO
                            .also(|s| s.str = Some(RollRequirements::new(7, 3))),
                        AttributeCheckResult::new(
                            "Supplies retrieved.".into(),
                            vec![PotionsToHero(2), LvlUpToHero(1)],
                        ),
                        AttributeCheckResult::new(
                            "Some supplies lost.".into(),
                            vec![PotionsToHero(1), DamageToAll(5)],
                        ),
                        AttributeCheckResult::new(
                            "The wagon breaks apart.".into(),
                            vec![EnemiesSpawn(1), DamageToHeroAttribute(STA, 1)],
                        ),
                    )),
                ),
                Action::new(
                    "Use magic to lift the wagon.".into(),
                    Executor::AttributeCheck(AttributeCheck::new(
                        AttributeRequirements::ZERO
                            .also(|s| s.int = Some(RollRequirements::new(6, 2))),
                        AttributeCheckResult::new(
                            "Supplies secured effortlessly.".into(),
                            vec![BonusToHeroAttribute(INT, 1), PotionsToAll(1)],
                        ),
                        AttributeCheckResult::new(
                            "Magic backfires.".into(),
                            vec![PotionsToHero(1), DamageToHeroAttribute(INT, 1)],
                        ),
                        AttributeCheckResult::new(
                            "Wagon collapses, attracting enemies.".into(),
                            vec![EnemiesSpawn(2), DamageToHeroAttribute(STA, 1)],
                        ),
                    )),
                ),
                Action::new(
                    "Try to push the wagon free.".into(),
                    Executor::Simple("Leave it behind. No risk, but no reward.", vec![]),
                ),
            ],
        ),
    ];

    CampaignMission {
        name: "First Contact",
        briefing: BRIEFING_1,
        debriefing_success: DEBRIEFING_SUCCESS_1,
        debriefing_failure: DEBRIEFING_FAILURE_1,
        spec: CampaignMissionSpec {
            zones: vec![
                CampaignMissionZone {
                    level: Home,
                    units: 0,
                    events: vec![],
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 0,
                    events: events.clone(),
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 5,
                    events: events.clone(),
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 0,
                    events: events,
                },
            ],
        },
    }
}

fn mission2() -> CampaignMission {
    let goblin_events = vec![];
    let orcs_events = vec![];
    CampaignMission {
        name: "Orcish Onslaught",
        briefing: BRIEFING_2,
        debriefing_success: DEBRIEFING_SUCCESS_2,
        debriefing_failure: DEBRIEFING_FAILURE_2,
        spec: CampaignMissionSpec {
            zones: vec![
                CampaignMissionZone {
                    level: Home,
                    units: 0,
                    events: vec![],
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 6,
                    events: goblin_events.clone(),
                },
                CampaignMissionZone {
                    level: Level2,
                    units: 4,
                    events: orcs_events.clone(),
                },
                CampaignMissionZone {
                    level: Level2,
                    units: 3,
                    events: orcs_events,
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 5,
                    events: goblin_events.clone(),
                },
            ],
        },
    }
}

fn mission3() -> CampaignMission {
    let goblin_events = vec![];
    let orcs_events = vec![];
    let dk_events = vec![];

    CampaignMission {
        name: "The Black Blade",
        briefing: BRIEFING_3,
        debriefing_success: DEBRIEFING_SUCCESS_3,
        debriefing_failure: DEBRIEFING_FAILURE_3,
        spec: CampaignMissionSpec {
            zones: vec![
                CampaignMissionZone {
                    level: Home,
                    units: 0,
                    events: vec![],
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 8,
                    events: goblin_events.clone(),
                },
                CampaignMissionZone {
                    level: Level2,
                    units: 7,
                    events: orcs_events.clone(),
                },
                CampaignMissionZone {
                    level: Level3,
                    units: 1,
                    events: dk_events,
                },
                CampaignMissionZone {
                    level: Level2,
                    units: 6,
                    events: orcs_events,
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 10,
                    events: goblin_events,
                },
            ],
        },
    }
}

const DESCRIPTION: &'static str = "
The land of Eldoria is under siege. A relentless horde of goblins, orcs, and dark knights have stormed across the borders, pillaging villages and spreading chaos. As the commander of the Allied Defense Forces, you must reclaim lost territory, protect civilians, and put an end to this invasion before it engulfs the kingdom.
Your strategy and tactical decisions will determine the fate of Eldoria. Stand firm, rally your forces, and drive back the green-skinned menace!";

const ENDING: &'static str = "
With Malgrin’s defeat, the Green Invaders have been scattered, and the kingdom is safe once more. The people of Eldoria rejoice, singing songs of your bravery and leadership. But war is never truly over—new threats will rise, and the kingdom will look to its defenders again. For now, enjoy the peace you have won, Commander.
";

const BRIEFING_1: &'static str = "Commander, we have reports of goblin scouts raiding border villages. This is a clear prelude to a larger invasion. Your mission is to intercept the goblin raiders, eliminate their forward outposts, and secure the region before they establish a foothold. Expect light resistance, but stay vigilant. Where there are goblins, more threats may follow.";
const DEBRIEFING_SUCCESS_1: &'static str = "Excellent work, Commander! The goblins have been routed, and their foothold has been eliminated. With this region secured, we can begin fortifying our defenses. But this was only the beginning—expect stronger forces ahead.";
const DEBRIEFING_FAILURE_1: &'static str = "The goblins have overrun our forces, and their outposts remain intact. This failure puts the kingdom at greater risk. You must regroup and launch another attack to reclaim the region. Try again when you are ready.";

const BRIEFING_2: &'static str = "The goblins were merely the vanguard. Our scouts report a massive orc warband marching towards the city of Dawnkeep. If they breach its defenses, thousands will perish. We must intercept the orcs before they reach the city and break their advance. Expect heavily armored warriors and brutal melee combat. Utilize defenses and ranged attacks to weaken their assault.";
const DEBRIEFING_SUCCESS_2: &'static str = "Victory is ours! The orcs have been crushed, and Dawnkeep remains safe. The enemy is regrouping, but we have bought precious time to reinforce our positions. Prepare for the final battle ahead.";
const DEBRIEFING_FAILURE_2: &'static str = "Dawnkeep has fallen. The orcs have razed the city, and many lives have been lost. This failure cannot stand! We must gather our forces and try again before the enemy tightens their grip. Prepare to launch a counteroffensive.";

const BRIEFING_3: &'static str = "The mastermind behind this invasion has revealed himself—a Dark Knight known as Lord Malgrin. He commands the remnants of the goblin and orc forces, and he has fortified his stronghold deep within the Blackstone Mountains. This is our final chance to end the invasion. You must infiltrate the stronghold, defeat Malgrin, and shatter the enemy’s leadership once and for all.";
const DEBRIEFING_SUCCESS_3: &'static str = "Malgrin is dead, and the enemy army is in full retreat! With their leader vanquished, the invasion collapses. You have saved Eldoria and restored peace to the land. The kingdom will forever honor your name.";
const DEBRIEFING_FAILURE_3: &'static str = "Our forces have been repelled, and Malgrin still stands. We cannot let his reign of terror continue. Regroup your army, rethink your strategy, and strike again when you are ready. The fate of Eldoria rests in your hands.";
