# System

Given the mission in campaign. Specify 2 path to heroes. Each path MUST lead to the same final location.
Each path contains 3-5 locations.

Each location MUST contain:

- Name of location
- Description of location
- Enemies: type and count

You MUST return result in JSON

Example:

```
{
  "heroes_start_location": {
    "name": "Moruvia Town Square",
    "description": "The muddy center of Moruvia, typically bustling with dissatisfied merchants, is now quiet, startled silent by goblin antics. It's safe here to rally and plan your next step."
  },
  "path_right": {
    "locations": [
      {
        "name": "Farmer Elden's Barn",
        "description": "An old wooden barn on the outskirts of town, usually filled with cows and chickens. Now overrun by mischievous Goblins chasing terrified livestock.",
        "enemies": [
          {
            "type": "Goblin",
            "count": 3
          }
        ]
      },
      {
        "name": "Riverside Market",
        "description": "The outdoor stalls are overturned with produce scattered along the muddy riverbanks. Goblins are joyfully tossing fruits at passersby.",
        "enemies": [
          {
            "type": "Goblin",
            "count": 4
          }
        ]
      },
      {
        "name": "Old Mill",
        "description": "The dusty old mill where the Goblin leader is rumored to hide, mischievously plotting further chaos. This seems to be their temporary headquarters.",
        "enemies": [
          {
            "type": "Goblin",
            "count": 5
          }
        ]
      }
    ]
  },
  "path_left": {
    "locations": [
      {
        "name": "Moruvia Blacksmith",
        "description": "The forge's fire is spilling sparks while Goblins recklessly wave stolen tools, denting armored plates and gleefully setting minor fires.",
        "enemies": [
          {
            "type": "Goblin",
            "count": 2
          }
        ]
      },
      {
        "name": "Bakery Alley",
        "description": "The sweet aroma of baking bread contrasts sharply with Goblins throwing dough at fearful bakers and hiding pies in unfortunate locations.",
        "enemies": [
          {
            "type": "Goblin",
            "count": 3
          }
        ]
      },
      {
        "name": "Old Mill",
        "description": "The dusty old mill where the Goblin leader is rumored to hide, mischievously plotting further chaos. This seems to be their temporary headquarters.",
        "enemies": [
          {
            "type": "Goblin",
            "count": 5
          }
        ]
      }
    ]
  }
}
```

# User

Mission:

```
{
  "id": 1,
  "name": "Goblin Welcome",
  "briefing": "Green-skinned troublemakers have infested the muddy streets of Moruvia. They're stealing chickens, vandalizing signposts, and making a complete mess of things, which admittedly isn't too different from normal days here. Still, someone must stop these annoying Goblins before they think they own the place. Grab your gear (like it or not), and clear out the Goblin infestation before they eat all livestock!",
  "enemies": [
    {
      "type": "Goblin",
      "count": 6
    }
  ],
  "debriefing_success": "You've managed to rid the town of those pesky Goblins! Surprised townspeople applaud cautiously, checking pockets to ensure they're empty on their own terms. You've earned at least a minute of appreciation, and even complaints seem slightly warmer today.",
  "debriefing_failure": "The Goblins have humiliated you thoroughly. They're laughing loudly as you run from their rusty daggers. The folks of Moruvia shake their heads sadly, though some laugh quietly. Embarrassing, but perhaps you'll do better against less coordinated foes…",
  "next_mission_success": 2,
  "next_mission_failure": 3
}
```