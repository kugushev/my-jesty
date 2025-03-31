use crate::app::campaign::{Campaign, CampaignMission, CampaignMissionSpec, CampaignMissionZone};
use crate::app::event::action::attribute_check::AttributeCheck;
use crate::app::event::action::attribute_check_result::AttributeCheckResult;
use crate::app::event::action::attribute_requirements::{AttributeRequirements, RollRequirements};
use crate::app::event::action::consequence::Consequence;
use crate::app::event::action::executor::Executor;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::mission::map::zone::zone_level::ZoneLevel::*;
use alloc::string::{String, ToString};
use alloc::vec;
use pd::fs;
use pd::fs::{FileOptions, FileOptionsExt, Fs, Path};
use Consequence::*;

pub fn green_invaders_old() -> Campaign {
    let campaign = Campaign {
        name: "Old Green Invaders".to_string(),
        description: DESCRIPTION.to_string(),
        ending: ENDING.to_string(),
        missions: vec![mission1(), mission2(), mission3()],
    };
    let json = serde_json::to_string(&campaign).expect("CampaignJson serialization failed");
    dump(json);

    campaign
}

fn dump(campaign: String) -> Result<(), fs::error::ApiError> {
    let fs = Fs::Cached();

    const DIR: &Path = "temp";
    const FILE: &Path = "temp/dump.json";

    let exists = fs.metadata(FILE).is_ok();

    if exists {
        println!("file already exists, overwriting");
    } else {
        println!("file doesn't exists, creating new");

        // Create dir:
        fs.create_dir(DIR)?;
    }

    let mut file = fs.open(FILE, FileOptions::new().write(true))?;
    let bytes_written = fs.write(&mut file, campaign.as_bytes())?;
    println!("Wrote {} bytes", bytes_written);

    Ok(())
}

fn mission1() -> CampaignMission {
    let events = vec![
        Event::new(
            "Goblin Ambush".into(),
            "Your scouts report goblins hiding in the trees, waiting for the perfect moment to strike.".into(),
            vec![
                Action::new(
                    "Charge into the ambush!".into(),
                    Executor::Simple {
                        label: "Heroes take damage, but goblins are eliminated.".to_string(),
                        consequences: vec![SmallDamageToAll]
                    },
                ),
                Action::new(
                    "Flank around and attack first.".into(),
                    Executor::AttributeCheck(AttributeCheck::new(
                        AttributeRequirements::ZERO
                            .also(|s| s.agl = Some(RollRequirements::new(6, 2))),
                        AttributeCheckResult::new(
                            "Enemies defeated before they react.".into(),
                            vec![LvlUpHero],
                        ),
                        AttributeCheckResult::new(
                            "Some goblins escape and hit the hero".into(),
                            vec![BonusToHeroAGL, MediumDamageToHero],
                        ),
                        AttributeCheckResult::new(
                            "Goblins spot you and counterattack.".into(),
                            vec![MediumDamageToAll],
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
                            vec![LvlUpHero],
                        ),
                        AttributeCheckResult::new(
                            "Goblins notice the trick late.".into(),
                            vec![OnePotionToHero, SmallDamageToAll],
                        ),
                        AttributeCheckResult::new(
                            "Hero caught off guard.".into(),
                            vec![CriticalDamageToHero],
                        ),
                    )),
                ),
                Action::new(
                    "Retreat and avoid confrontation.".into(),
                    Executor::Simple{
                        label: "Leave it behind. No risk, but no reward.".to_string(),
                        consequences: vec![]
                    },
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
                            vec![CoupleOfPotionsToHero, LvlUpHero],
                        ),
                        AttributeCheckResult::new(
                            "Some supplies lost.".into(),
                            vec![OnePotionToHero, SmallDamageToAll],
                        ),
                        AttributeCheckResult::new(
                            "The wagon breaks apart.".into(),
                            vec![TraumaToAllSTA],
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
                            vec![BonusToHeroINT, OnePotionToAll],
                        ),
                        AttributeCheckResult::new(
                            "Magic backfires.".into(),
                            vec![OnePotionToHero, TraumaToHeroINT],
                        ),
                        AttributeCheckResult::new(
                            "Wagon collapses".into(),
                            vec![TraumaToHeroSTA, TraumaToHeroSTA],
                        ),
                    )),
                ),
                Action::new(
                    "Try to push the wagon free.".into(),
                    Executor::Simple {
                        label: "Leave it behind. No risk, but no reward.".to_string(),
                        consequences: vec![]
                    },
                ),
            ],
        ),
    ];

    CampaignMission {
        name: "First Contact".to_string(),
        briefing: BRIEFING_1.to_string(),
        debriefing_success: DEBRIEFING_SUCCESS_1.to_string(),
        debriefing_failure: DEBRIEFING_FAILURE_1.to_string(),
        spec: CampaignMissionSpec {
            zones: vec![
                CampaignMissionZone {
                    level: Home,
                    units: 0,
                    events: vec![],
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 2,
                    events: events.clone(),
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 5,
                    events: events.clone(),
                },
                CampaignMissionZone {
                    level: Level1,
                    units: 3,
                    events,
                },
            ],
        },
    }
}

fn mission2() -> CampaignMission {
    let goblin_events = vec![];
    let orcs_events = vec![];
    CampaignMission {
        name: "Orcish Onslaught".to_string(),
        briefing: BRIEFING_2.to_string(),
        debriefing_success: DEBRIEFING_SUCCESS_2.to_string(),
        debriefing_failure: DEBRIEFING_FAILURE_2.to_string(),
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
        name: "The Black Blade".to_string(),
        briefing: BRIEFING_3.to_string(),
        debriefing_success: DEBRIEFING_SUCCESS_3.to_string(),
        debriefing_failure: DEBRIEFING_FAILURE_3.to_string(),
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
