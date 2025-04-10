
use alloc::vec;
use crate::app::campaign::mission_info::{MissionInfo, MissionsInfo};

pub fn get_missions() -> MissionsInfo {
    MissionsInfo {
  missions: vec! [
MissionInfo {
      id: 1,
      name: "Goblin Welcome",
      briefing: "Green-skinned troublemakers have infested the muddy streets of Moruvia. They're stealing chickens, vandalizing signposts, and making a complete mess of things, which admittedly isn't too different from normal days here. Still, someone must stop these annoying Goblins before they think they own the place. Grab your gear (like it or not), and clear out the Goblin infestation before they eat all livestock!",
      debriefing_success: "You've managed to rid the town of those pesky Goblins! Surprised townspeople applaud cautiously, checking pockets to ensure they're empty on their own terms. You've earned at least a minute of appreciation, and even complaints seem slightly warmer today.",
      debriefing_failure: "The Goblins have humiliated you thoroughly. They're laughing loudly as you run from their rusty daggers. The folks of Moruvia shake their heads sadly, though some laugh quietly. Embarrassing, but perhaps you'll do better against less coordinated foes…",
      next_mission_success: 2,
      next_mission_failure: 3
    },
MissionInfo {
      id: 2,
      name: "Orc Trouble",
      briefing: "The Goblins might've been annoying, but these Orcs mean business—mainly the murder-and-eat-you kind. They've already eaten a few tavern owners (bad luck for alcohol lovers everywhere). Time to clean your weapons, loosen armor straps, and stop these hungry, backwards-pants-wearing Orcs before Moruvia runs completely out of beer and innkeepers.",
      debriefing_success: "Orcs defeated! The citizens, though bitter from tavern closures, reluctantly admit admiration. You've managed to survive another round of inexplicable heroics. Good for you!",
      debriefing_failure: "These Orcs were tougher than expected. They pushed you around easily, laughing each time you fell into horse troughs and manure piles. Retreat was embarrassing but necessary; still, the townsfolk are beginning to doubt your competence.",
      next_mission_success: 4,
      next_mission_failure: 3
    },
MissionInfo {
      id: 3,
      name: "Goblin Redemption",
      briefing: "Having stumbled badly, it's time for redemption. Goblins, emboldened by your previous failure, have returned in number, more obnoxious and confident. Prove your worth by wiping out these monstrous nuisances once and for all—or forever become Moruvia’s favorite joke.",
      debriefing_success: "Redemption achieved! The Goblins lie defeated, your honor slightly less tarnished. The townspeople mutter something not-too-insulting about your skills, cautiously hopeful this isn't a fluke.",
      debriefing_failure: "Oh dear. Failing twice against mere Goblins is simply too embarrassing. Your courage lasted less time than the Public Executioner’s popularity. Unfortunately, Moruvia can tolerate incompetence once, not repeatedly. You've become a permanent laughingstock.",
      next_mission_success: 2,
      next_mission_failure: -1
    },
MissionInfo {
      id: 4,
      name: "Dark Knights Rising",
      briefing: "As if Goblins and Orcs weren't enough, now come the Dark Knights, loudly showcasing morals while chopping peasants in half. Beyond embarrassing, Moruvia nobility is down to just idiots and fools. It falls on you—reluctantly—to confront these armored braggarts. Silence their tedious speeches and swords alike, and restore dull normality!",
      debriefing_success: "You've somehow defeated the smug Dark Knights! The remaining peasants peek cautiously from hiding, astonished at your continued survival. Even the cows seem impressed. Celebrate cautiously; glory rarely lasts in Moruvia.",
      debriefing_failure: "Sadly, absurd bravery failed against armor and annoying words. The Dark Knights mock your failure loudly, emphasising honor repeatedly. Subtly shamefaced, you retreat for recovery—or eternal embarrassment.",
      next_mission_success: 5,
      next_mission_failure: 6
    },
MissionInfo {
      id: 5,
      name: "Final Green Offensive",
      briefing: "It's now or never! Enraged by your repeated victories, Goblins howl with fury, Orcs tighten backward pants, and Dark Knights prepare long dreadful speeches about honor. This is the fight for gloomy Moruvia’s future! Stand firm against the final wave of green madness, survive long enough, and just maybe—accidentally become heroes!",
      debriefing_success: "It's over! By skill (or luck), you've ended the Green Invader’s rampage. Goblins flee, Orcs collapse confused, Dark Knights accidentally injure each other practicing exaggerated sword salutes. Turns out, you're genuine heroes—or just incredibly stubborn. Either way, Moruvia grudgingly thanks you. Free drinks and spoiled vegetables await!",
      debriefing_failure: "Your final stand was spectacularly brief. Goblins mocked intensely, Orcs seasoned you earlier than expected, and Dark Knights bored everyone with endless honor recitals. Moruvia surrenders to permanent misery, your brief bravado forgotten swiftly.",
      next_mission_success: 0,
      next_mission_failure: -1
    },
MissionInfo {
      id: 6,
      name: "Folly's Last Chance",
      briefing: "Your earlier failure emboldened the enemy. Goblins laugh openly, Orcs plan an eating system, and Dark Knights loudly rehearse speeches. It's your last desperate chance—Moruvia’s final hope or final laugh. Gather every bit of courage and finish the Green Invaders for good!",
      debriefing_success: "Incredibly, against all odds and sense, you've pulled through! Goblins stunned, Orcs confused, and even Dark Knights stumble sadly mid-sentence about virtues. Moruvia’s citizens stare astonished: fools or heroes, nobody knows for sure. Either way, you've won, somewhat embarrassingly.",
      debriefing_failure: "And thus ends your disgraceful legend. Goblins shook heads, Orcs smacked lips appreciatively, and Dark Knights felt smug satisfaction during your defeat. Moruvia puts you alongside cautionary tales, swiftly forgotten. Better luck—or competence—next time!",
      next_mission_success: 5,
      next_mission_failure: -1
    }
  ]
}
}