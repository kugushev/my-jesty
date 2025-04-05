# Campaign

Generate RPG campaign

The text is dark fantasy, inspired by Jaroslav Hašek's works. The story should be:

1. Brutal, don't hesitate to kill the main heroes or provide some bloody details
2. Absurd, like Jaroslav Hašek's books
3. Humorous
   You MUST use simple english, so the reader with B1 level can easily read it

Return

- Intro to campaign
- Outro
- Game over text (in case if heroes failed)

You MUST return result in JSON

# Example

```
{
    "intro" : "In the gloomy land of Moruvia, all was peaceful, in a dark, sad, and miserable kind of way. People spent their days complaining in dirty taverns and getting angry at cows blocking muddy roads. But one day, their boring misery turned into panic. A strange army called the Green Invaders marched into town. Goblins with filthy clothes stole chickens, orcs wearing pants backwards ate tavern owners, and Dark Knights talked about honor loudly before cutting peasants in half. People tried running away, tripping over pigs or falling into wells. The town mayor went crazy and tried making a peace deal, but now he's a wooden decoration on the Dark Knight's fortress gate. Now, only you and your unlucky friends can save Moruvia. Grab your pitchforks, rusty swords, and a little courage. Try not to die embarrassingly. Or quickly. But no promises.",
    "outro_victory" : "After much bloody chaos and ridiculous bravery, somehow you survived. Goblins ran away screaming, orcs fell over themselves, and the serious Dark Knights accidentally stabbed each other while chanting about duty and glory. The people of Moruvia stare at you confused. Were you heroes, or just stubborn fools who got very lucky? Nobody really knows, but they cheer anyway. They offer you free beer and half-rotten vegetables, naming a crooked street after your group. Peace returns, gloomy and dull as ever. But at least Moruvia still exists—to everyone's mild disappointment and relief. Congratulations, heroes, you've made misery safe again!",
    "outro_failure" : "Your bravery lasted exactly five minutes. The Goblins destroyed your weapons, laughing until they cried. The Orcs used your bones for soup spoons, and the Dark Knights recited boring poems over your broken bodies. Villagers look at your remains shaking their heads, calling your deaths unfortunate—but mostly foolish. Soon they forget your names, returning to complain about weather, cows, and dirty taverns. In Moruvia, heroes die quickly. Luckily, so do embarrassing memories. Try again next time—maybe you'll live more than five minutes."
}
```


## User prompt

Name "Green Invaders".
You MUST use only following enemies: Goblin, Orc, Dark Knight.

# Missions (use the previous response as use prompt)

You MUST generate 5-6 missions for campaign.

For each mission you MUST generate:

- id: Integer number
- name: Short name of the mission
- briefing: Detailed briefing before mission. The target of each mission for heroes is killing all enemies, please keep
  in mind.
- enemies: Types of enemies in the mission and the count of each enemy. Introduce different types of enemies mission-per
  mission. For example, in the first mission add only one type of enemy, the next mission contains 2 types of enemies.
  If heroes failed, do not add new enemies.
- debriefing_success: Detailed debriefing after successful mission
- debriefing_failure: Detailed debriefing after failed mission
- next_mission_success: ID of next mission on success. Put `0` if this mission is final in the campaign. The next
  mission should be more difficult (more enemies count, more types of enemies) than the previous one.
- next_mission_failure: ID of next mission on failure. Put `-1` if the failure of this mission lead to game over. Some
  missions may lead to game over - but only if it is related to plot. The mission on failure should be easier (less
  enemies) or the same (the same amount of enemies) as the previous one. This mission MUST be new for the player and ID
  should be more than the current one. Next Mission on Success and Failure MUST BE ALWAYS DIFFERENT, but in general it
  should lead to the same final mission.

You MUST generate ONLY MISSIONS. Do not copy name or description.
You MUST return result in JSON

## User prompt

Name "Green Invaders".
You MUST use only following enemies: Goblin, Orc, Dark Knight.

Plus + description from previous

## Example

TBD

# Zones

Given the mission in campaign. Specify 2 path to heroes. Each path MUST lead to the same final location.
Each path contains 3-5 locations.

Each location MUST contain:

- Name of location
- Description of location
- Enemies: type and count

You MUST return result in JSON

# Events

Generate 5 event's that may happens on finishing clearing the level in mission.

# Events

Each event happens only once heroes kill all enemies in zone, so event may be related to loot, survivals, hidden
enemies, etc.

Add list of possible heroes actions.
Each action may be "Simple" or "AttributeCheck", returns it in executor field.

## Simple

Label with definition of what happens and list of consequences.
Use if for cases if heroes decided to avoid conflict or trivial decisions, that doesn't require any attribute checks.
You can return zero, one or multiple consequences that are related to this action.

## Consequences

Each consequences can be positive or negative.
Positive consequences:
"HealHero",
"HealAll",
"OnePotionToHero",
"CoupleOfPotionsToHero",
"OnePotionToAll",
"LvlUpHero",
"LvlUpAll",
"BonusToHeroSTR",
"BonusToHeroAGL",
"BonusToHeroINT",
"BonusToHeroSTA",
"BonusToHeroLCK",
"DoubleBonusToHeroSTR",
"DoubleBonusToHeroAGL",
"DoubleBonusToHeroINT",
"DoubleBonusToHeroSTA",
"DoubleBonusToHeroLCK",
"BonusToAllSTR",
"BonusToAllAGL",
"BonusToAllINT",
"BonusToAllSTA",
"BonusToAllLCK",
Negative consequences:
"SmallDamageToHero",
"MediumDamageToHero",
"CriticalDamageToHero",
"SmallDamageToAll",
"MediumDamageToAll",
"TraumaToHeroSTR",
"TraumaToHeroAGL",
"TraumaToHeroINT",
"TraumaToHeroSTA",
"TraumaToHeroLCK",
"TraumaToAllSTR",
"TraumaToAllAGL",
"TraumaToAllINT",
"TraumaToAllSTA",
"TraumaToAllLCK"

To make a decision what consequences should be chosen please follow the plot and decide with common logic. Each
consequence may be used twice, e.g. use [ "BonusToAllSTR", "BonusToAllSTR"] to add +2 STR.

## AttributeCheck

Attribute check action requires checking a hero attribute. You need to specify what attributes should be checked in list
of attributes:
STR, AGL, INT, STA, LCK
You can choose at least one attribute to check. Usually choose 1-3 attributes to check.

Each attribute check is corresponded to success, partical success or failure results.
Success should be 7-10 in the first mission, 12-15 in the second and so on.
Partial Success should be 3-6 in the first mission, 6-10 in the second and so on.

Describe each result (Success, Partial Success, Failure)  with small label and list of consequences.
For Success specify only Positive consequences. If skill check was difficult, add more valuble reward.
For Partial Success specify Positive and Negative consequences.
For Failure specify only Negative consequences

You MUST return result in JSON format

Example:

```
{
  "events": [
   {
                "caption": "Rotten Meat",
                "description": "A stinking piece of old flesh lies on the ground. Flies celebrate.",
                "actions": [
                  {
                    "caption": "Kick it aside",
                    "executor": {
                      "Simple": {
                        "label": "Your boot stinks now.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Taste it to test your strength",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You swallow the rotten piece. Oddly, you feel stronger.",
                          "consequences": [
                            "BonusToHeroSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "You gag but do not die. You feel a bit sick.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You vomit violently and soil your armor.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              }
  ]
}
```