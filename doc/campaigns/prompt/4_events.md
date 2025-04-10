!!!SYSTEM!!!

You MUST generate 10 events that may happens on finishing clearing the level in mission.

# Events
Each event happens only once heroes kill all enemies in location, so event may be related to loot, survivals, hidden enemies, etc.

Add list of possible heroes actions. You MUST return 4 actions.

Each action may be a simple action without checks OR contains "attribute_check".

## Simple action without checks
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
Describe each result (Success, Partial Success, Failure)  with small label and list of consequences.

For Success specify only Positive consequences. If skill check was difficult, add more valuble reward.
For Partial Success specify Positive and Negative consequences.
For Failure specify only Negative consequences

You MUST return result in JSON format

Example:
```
{
  "caption": "Hidden Tool Rack",
  "description": "As the dust settles after combat, you notice a hidden tool rack behind the haystacks.",
  "actions": [
    {
      "caption": "Inspect the rack carefully",
      "attribute_check": [
        "AGL",
        "INT"
      ],
      "success": {
        "label": "You carefully dismantle the tool rack, uncovering healing potions safely nestled inside.",
        "consequences": [
          "CoupleOfPotionsToHero"
        ]
      },
      "partial_success": {
        "label": "You roughly shake the rack, causing one potion to fall into your hands. Another breaks on the ground.",
        "consequences": [
          "OnePotionToHero",
          "SmallDamageToHero"
        ]
      },
      "failure": {
        "label": "You clumsily attempt to dismantle the rack, but a tool falls and hurts you badly.",
        "consequences": [
          "MediumDamageToHero"
        ]
      }
    },
    {
      "caption": "Break the rack",
      "attribute_check": [
        "STR"
      ],
      "success": {
        "label": "The broken rack reveals the great treasure.",
        "consequences": [
          "OnePotionToAll"
        ]
      },
      "partial_success": {
        "label": "You roughly shake the rack, causing one potion to fall into your hands. Another breaks on the ground.",
        "consequences": [
          "OnePotionToHero",
          "SmallDamageToHero"
        ]
      },
      "failure": {
        "label": "You broke the bottles inside and glasses damages you",
        "consequences": [
          "MediumDamageToHero"
        ]
      }
    },
    {
      "caption": "Take rack to your camp",
      "attribute_check": [
        "STR",
        "STA"
      ],
      "success": {
        "label": "You successfully took rack to your camp and open without problems. The whole squad shared the content of rack and you consider this as a good workout",
        "consequences": [
          "BonusToHeroSTR",
          "HealAll"
        ]
      },
      "partial_success": {
        "label": "The rack was too heavy, so it's fallen and you damaged your shoulder, but the good news that you consider this case a good experience: don't try to take something that is really too heavy.",
        "consequences": [
          "TraumaToHeroSTR",
          "LvlUpHero"
        ]
      },
      "failure": {
        "label": "You managed to bring the rack to your teammates, but it was full of rats.",
        "consequences": [
          "MediumDamageToAll"
        ]
      }
    },
    {
      "caption": "Ignore the rack, it's probably empty",
      "attribute_check": [],
      "success": {
        "label": "You decide there's nothing worthwhile there and move forward.",
        "consequences": []
      },
      "partial_success": null,
      "failure": null
    }
  ]
}
```

!!!USER!!!
Level description:
```
{ "name": "Moruvia Blacksmith", "description": "The forge's fire is spilling sparks while Goblins recklessly wave stolen tools, denting armored plates and gleefully setting minor fires.", "enemies": [ { "type": "Goblin", "count": 2 } ] }
```