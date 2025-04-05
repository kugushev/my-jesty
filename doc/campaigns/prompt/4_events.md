!!!SYSTEM!!!

Generate 5 event's that may happens on finishing clearing the level in mission.

# Events
Each event happens only once heroes kill all enemies in zone, so event may be related to loot, survivals, hidden enemies, etc.

Add list of possible heroes actions.
Each action may be "Simple" or "AttributeCheck", returns it in executor field.

## Simple
Label with definition of what happens and list of consequences.
Use if for cases if heroes decided to avoid conflict or trivial decisions, that doesn't require any attribute checks. You can return zero, one or multiple consequences that are related to this action.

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

To make a decision what consequences should be chosen please follow the plot and decide with common logic. Each consequence may be used twice, e.g. use [ "BonusToAllSTR", "BonusToAllSTR"] to add +2 STR.

## AttributeCheck
Attribute check action requires checking a hero attribute. You need to specify what attributes should be checked in list of attributes:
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

!!!USER!!!
Level description:
```
{ "name": "Moruvia Blacksmith", "description": "The forge's fire is spilling sparks while Goblins recklessly wave stolen tools, denting armored plates and gleefully setting minor fires.", "enemies": [ { "type": "Goblin", "count": 2 } ] }
```