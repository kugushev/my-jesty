pub const HOMECOMING: &'static str = r#"
{
  "name": "Homecoming",
  "description": "\nThe land is in shambles. You return from distant wars, hoping for peace, but absurd horrors greet you. Rotten feasts, ghostly tax collectors, and a sneering baron who milks the peasants for every copper. Death and laughter go hand in hand: a dark comedy of blood and injustice. You stand at the edge of this madness—battered, but still fighting.\n",
  "ending": "\nAt last, the demon-baron falls. The castle crumbles, and the peasants rejoice in strange relief—though they still owe taxes to whoever claims the throne next. Your heroes are soaked in blood, but at least the mocking laughter is gone. In this land, freedom is never free, but for now, you have given the folk a moment’s hope. And that, in this ridiculous world, might be enough.\n",
  "missions": [
    {
      "name": "Overture to Ruin",
      "briefing": "You come home from the front lines to find muddy roads taxed by the baron, while undead dogs roam freely. A beggar thanks you, then is trampled by a noble’s horse. Absurd cruelty grows daily. Clear out the beasts and bring a little sanity—if that’s even possible.",
      "debriefing_success": "Well done. The roads are safer, and the peasants cheer hopelessly. The baron still taxes them for every breath, but at least the undead menace is gone.",
      "debriefing_failure": "Your bones lie scattered and your pride shattered. The baron cackles and demands you try again, or pay even greater tax. Return when you are ready.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level1",
            "units": 2,
            "events": [
              {
                "caption": "Peasant’s Last Copper",
                "description": "A dying peasant tries to hand you a rusty coin, then collapses in a puddle of blood.",
                "actions": [
                  {
                    "caption": "Take coin respectfully",
                    "executor": {
                      "Simple": {
                        "label": "You accept the coin with pity. No immediate effect.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Ignore the peasant",
                    "executor": {
                      "Simple": {
                        "label": "You walk away. The stench follows you.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Tax Collector Phantom",
                "description": "A ghost wearing a noble's wig tries to collect taxes even in death.",
                "actions": [
                  {
                    "caption": "Bribe the ghost with jokes",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "The ghost laughs so hard it drops some coins for you.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "The ghost is amused but slaps you lightly first.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroLCK"
                          ]
                        },
                        "failure": {
                          "label": "Ghost curses you and tries to possess your body.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Attack the phantom",
                    "executor": {
                      "Simple": {
                        "label": "You swipe at thin air. It drifts away, bored by your aggression.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Alley of Rotted Carts",
                "description": "Broken carts brimming with rotting corpses of farm animals. The stench of decay is overwhelming.",
                "actions": [
                  {
                    "caption": "Check for useful items",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "You find hidden potions among the filth.",
                          "consequences": [
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You cut your hand on a goat’s bone but snatch one potion.",
                          "consequences": [
                            "OnePotionToHero",
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You slip in gore, catching a nasty infection.",
                          "consequences": [
                            "TraumaToHeroSTA"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Burn the carts",
                    "executor": {
                      "Simple": {
                        "label": "You set them alight. The stench is even worse, but the area is cleared.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Beggar’s Scream",
                "description": "A one-legged beggar howls about the baron stealing his other leg. He begs for help.",
                "actions": [
                  {
                    "caption": "Give him a bandage",
                    "executor": {
                      "Simple": {
                        "label": "He thanks you weakly, but nothing else changes.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Listen to his tale",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "You endure his whining and learn a secret about the baron.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "His story is so long you nearly pass out, but gain a small boon.",
                          "consequences": [
                            "TraumaToHeroINT",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "You faint from boredom and he robs you ironically.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Dead Cow Roadblock",
                "description": "A massive dead cow blocks the path. Flies buzz loudly in your ears.",
                "actions": [
                  {
                    "caption": "Pull the carcass aside",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "You drag it away easily, finding some potions under it.",
                          "consequences": [
                            "CoupleOfPotionsToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You move it but strain your back horribly.",
                          "consequences": [
                            "BonusToHeroSTR",
                            "TraumaToHeroSTA"
                          ]
                        },
                        "failure": {
                          "label": "It topples on you, leaving you hurt and stinking.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Walk around in the mud",
                    "executor": {
                      "Simple": {
                        "label": "Your boots are ruined, but you avoid lifting that beast.",
                        "consequences": []
                      }
                    }
                  }
                ]
              }
            ]
          },
          {
            "level": "Level1",
            "units": 3,
            "events": [
              {
                "caption": "Bandit Cookout",
                "description": "A ragged group grills rat meat. They wave a filthy apron and grin greedily.",
                "actions": [
                  {
                    "caption": "Join their meal",
                    "executor": {
                      "Simple": {
                        "label": "You taste greasy rat meat. Disgusting, but they share a bit of trust.",
                        "consequences": [
                          "HealHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Ask them to help fight undead dogs",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "They agree, offering stolen potions before leaving.",
                          "consequences": [
                            "CoupleOfPotionsToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "They help somewhat but demand your coin, hurting you in the process.",
                          "consequences": [
                            "OnePotionToHero",
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "They laugh and fling scorching grease at your face.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Wandering Headhunter",
                "description": "A masked figure hunts for heads. He eyes yours with businesslike interest.",
                "actions": [
                  {
                    "caption": "Pay him off",
                    "executor": {
                      "Simple": {
                        "label": "You toss him a coin or two. He nods eerily and moves on.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Try to outsmart him",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "You trick him into believing your head is cursed. He flees in terror.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He half-believes you but lands a punch before leaving.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "He scalps you for his trophy bag.",
                          "consequences": [
                            "TraumaToHeroSTR"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Pit of Arrogant Frogs",
                "description": "Frogs with tiny crowns croak insults at you from a slimy pit.",
                "actions": [
                  {
                    "caption": "Stomp around to scare them",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "They scatter, revealing hidden loot.",
                          "consequences": [
                            "BonusToHeroLCK",
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You slip in slime, and the frogs mock you fiercely.",
                          "consequences": [
                            "SmallDamageToHero",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "They swarm your legs with painful nips. Humiliating.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore them",
                    "executor": {
                      "Simple": {
                        "label": "Their mocking croaks echo as you depart, slightly annoyed.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Nun of Strange Candle",
                "description": "A nun prays over a black candle dripping purple wax, whispering for the lost.",
                "actions": [
                  {
                    "caption": "Ask for her blessing",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "A warm glow soothes you. Luck blooms in your heart.",
                          "consequences": [
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "She blesses you slightly, but the wax burns your skin.",
                          "consequences": [
                            "HealHero",
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "She labels you a heretic and curses you.",
                          "consequences": [
                            "TraumaToHeroLCK"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Extinguish the candle",
                    "executor": {
                      "Simple": {
                        "label": "She gasps and flees in shock, leaving a swirl of purple smoke.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Pack of Undead Dogs",
                "description": "Starving undead hounds gnaw on a noble's wig. They snarl, eyes glowing.",
                "actions": [
                  {
                    "caption": "Attack them head-on",
                    "executor": {
                      "Simple": {
                        "label": "You crush them, though bites and bruises follow.",
                        "consequences": [
                          "MediumDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try a necromantic trick",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "Your magic ends their unholy bonds.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Only half the pack is dispelled. The rest wound you.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "They feed on your dark energy, growing stronger.",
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
        ]
      }
    },
    {
      "name": "Feast of Fools",
      "briefing": "The baron’s men hold a twisted banquet, forcing peasants to eat and serve rotten meat. A monstrous knight lurks outside town. End this lurid feast and face the knight’s deadly presence.",
      "debriefing_success": "You disrupt the mad banquet. The baron hurls insults but retreats to scheme again. The monstrous knight is defeated. Peasants celebrate with stale bread.",
      "debriefing_failure": "Humiliation or brutal wounds force you to flee. The baron doubles taxes on your kin. Return when ready for another attempt.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level1",
            "units": 3,
            "events": [
              {
                "caption": "Rotten Banquet Table",
                "description": "A table overflows with moldy bread and suspicious stew. Servants giggle as they stir.",
                "actions": [
                  {
                    "caption": "Taste the stew",
                    "executor": {
                      "Simple": {
                        "label": "You gulp it down. Your gut churns in protest.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Analyze the poison",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You identify and neutralize the toxins, finding a hidden formula.",
                          "consequences": [
                            "BonusToHeroINT",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You figure out part of the formula but ingest some poison.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "You are too slow and vomit violently.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Drunken Guard",
                "description": "A guard sways with sour wine, mocking peasants and brandishing a rusty blade.",
                "actions": [
                  {
                    "caption": "Knock him out quickly",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "He drops like a sack, and you claim his spare coins.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He fights back, leaving bruises on you.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "He stabs you clumsily but painfully.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Offer him more wine",
                    "executor": {
                      "Simple": {
                        "label": "He chugs till he passes out. Easy to handle.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Enraged Cook",
                "description": "A sweaty cook swings a filthy cleaver, screaming about unfair wages.",
                "actions": [
                  {
                    "caption": "Reason with him",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "He calms down and reveals a stash of supplies.",
                          "consequences": [
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "He half-listens but still slashes your arm before giving up.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "He strikes in blind rage, causing deep wounds.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Run away",
                    "executor": {
                      "Simple": {
                        "label": "Better flee than get chopped. You keep your limbs—for now.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Jeering Nobles",
                "description": "Minor nobles laugh at your ragged appearance, demanding you dance for their amusement.",
                "actions": [
                  {
                    "caption": "Perform the dance poorly",
                    "executor": {
                      "Simple": {
                        "label": "They sneer and toss stale bread at you. Your pride is hurt.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Show off agility",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "They gape at your nimble moves, tossing you a small reward.",
                          "consequences": [
                            "BonusToHeroAGL",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "They pelt you with rotten fruit but applaud your effort.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "You slip, humiliating yourself and injuring your nose.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Stampede of Swine",
                "description": "Frightened pigs rush through the hall, trampling people and furniture.",
                "actions": [
                  {
                    "caption": "Calm the pigs",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "They settle around you. A grateful farmer hands you a curative.",
                          "consequences": [
                            "HealAll"
                          ]
                        },
                        "partial_success": {
                          "label": "Some pigs slow down, but a few chomp your ankles.",
                          "consequences": [
                            "SmallDamageToAll",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "They barrel into you, leaving bruises and muddy shame.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Dodge them",
                    "executor": {
                      "Simple": {
                        "label": "You step out of their path, letting the herd pass.",
                        "consequences": []
                      }
                    }
                  }
                ]
              }
            ]
          },
          {
            "level": "Level2",
            "units": 1,
            "events": [
              {
                "caption": "Knight’s Challenge",
                "description": "A towering knight stands alone, his horned visor hiding bloody intentions.",
                "actions": [
                  {
                    "caption": "Challenge him in single combat",
                    "executor": {
                      "Simple": {
                        "label": "You clash weapons. He is strong, and you suffer minor wounds.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try to lower his visor with magic",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You slam it shut, confusing him momentarily.",
                          "consequences": [
                            "BonusToHeroINT",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You partly close it, but he smacks you with his gauntlet.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "He catches you casting and punishes you severely.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Broken Bridge Duel",
                "description": "The knight stands on a crumbling bridge, daring you to cross and fight.",
                "actions": [
                  {
                    "caption": "Leap the gap",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You land behind him, delivering a decisive blow.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You slip mid-jump, grazing him lightly at least.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "You crash into the gap, injuring yourself badly.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Circle around the bridge",
                    "executor": {
                      "Simple": {
                        "label": "You avoid the gap entirely but keep the knight in sight.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Shrieking Banshee Ally",
                "description": "A banshee flutters nearby, screaming to aid the knight. The sound chills your blood.",
                "actions": [
                  {
                    "caption": "Stuff ears with rags",
                    "executor": {
                      "Simple": {
                        "label": "You block some noise, though you still feel rattled.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Attempt exorcism",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You banish the banshee, isolating the knight.",
                          "consequences": [
                            "BonusToAllINT"
                          ]
                        },
                        "partial_success": {
                          "label": "She fades partly but screeches at you in anger.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToAllINT"
                          ]
                        },
                        "failure": {
                          "label": "Her scream tears at your mind, felling you in pain.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Exposed Weak Spot",
                "description": "A gap in the knight’s armor shows near his ribcage. It seems vulnerable if struck correctly.",
                "actions": [
                  {
                    "caption": "Strike the crack with force",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "Your blow lands perfectly, shattering part of his defense.",
                          "consequences": [
                            "LvlUpAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You bruise him. Your weapon vibrates painfully.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToAllSTR"
                          ]
                        },
                        "failure": {
                          "label": "You overextend and receive a punishing counterstrike.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Distract him instead",
                    "executor": {
                      "Simple": {
                        "label": "He looks away, but you gain no real advantage.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Final Blow",
                "description": "Blood drips from the knight’s armor as he lifts his sword for a last strike.",
                "actions": [
                  {
                    "caption": "Parry with all your might",
                    "executor": {
                      "Simple": {
                        "label": "You block the strike but your arms scream in pain.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Use cunning to dodge",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You slip behind him, landing your finishing stab.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You dodge partially, receiving a painful cut.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "His sword pierces your chest, sending you reeling.",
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
        ]
      }
    },
    {
      "name": "Shadows in the Church",
      "briefing": "The baron lures you to a haunted church under pretense of 'redemption.' Possessed priests prowl the halls with eerie chanting. It reeks of entrapment. Proceed with caution.",
      "debriefing_success": "You purge the unholy corridors, thwarting the baron’s plot. He fears your growing power, but peasants still toil in misery. At least the church no longer groans with evil.",
      "debriefing_failure": "Illusions and dark rituals overwhelm you. The baron cackles, unimpressed. The cursed bells still toll. Ready yourself and return to confront the shadows.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level2",
            "units": 3,
            "events": [
              {
                "caption": "Whispering Statues",
                "description": "Marble saints whisper vile insults about your family line.",
                "actions": [
                  {
                    "caption": "Slam them with your weapon",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "They crack open, revealing a small hidden relic.",
                          "consequences": [
                            "BonusToHeroSTR",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You break one statue, but rubble hits you hard.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "A statue collapses on your foot. The pain is unreal.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore the voices",
                    "executor": {
                      "Simple": {
                        "label": "You walk away, trying not to let statues get in your head.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Blood-Stained Confessional",
                "description": "A confessional reeks of old blood. Metallic clinks and faint moans emanate from inside.",
                "actions": [
                  {
                    "caption": "Open the booth carefully",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You sidestep a blade trap inside and grab some healing potions.",
                          "consequences": [
                            "HealAll",
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "You dodge most blades, but suffer a nasty cut.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "Blades spring out and slice into your flesh.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Set the booth on fire",
                    "executor": {
                      "Simple": {
                        "label": "Flames consume the booth. The unsettling groans cease.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Possessed Choir",
                "description": "Pale singers stare skyward, their chant laced with dark power.",
                "actions": [
                  {
                    "caption": "Sing along to disrupt",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "Your harmonic counter breaks their trance briefly.",
                          "consequences": [
                            "BonusToAllINT"
                          ]
                        },
                        "partial_success": {
                          "label": "They falter but still claw at you in a frenzy.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToAllINT"
                          ]
                        },
                        "failure": {
                          "label": "Their unholy voices overwhelm your mind. Darkness closes in.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Flee the choir",
                    "executor": {
                      "Simple": {
                        "label": "You avoid their dreadful song. Ears still ring.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Cursed Holy Water",
                "description": "A basin of dark, bubbling liquid. A sulfuric odor stings your nostrils.",
                "actions": [
                  {
                    "caption": "Test it with a finger",
                    "executor": {
                      "Simple": {
                        "label": "It burns slightly, leaving a small welt.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try to cleanse it",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You utter a cleansing rite. The water brightens and cools.",
                          "consequences": [
                            "OnePotionToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "A partial success. You get splashed by tainted droplets.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "It erupts into scorching steam, searing everyone nearby.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Iron Gate Booby Trap",
                "description": "An iron gate slams down with spikes. A half-broken lever rests to the side.",
                "actions": [
                  {
                    "caption": "Force the gate up",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You lift it, letting everyone pass safely.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You open it enough, but your muscles scream in agony.",
                          "consequences": [
                            "BonusToHeroSTR",
                            "TraumaToHeroSTA"
                          ]
                        },
                        "failure": {
                          "label": "It’s too heavy! The spikes ruin your hand.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Look for another path",
                    "executor": {
                      "Simple": {
                        "label": "You find a dusty corridor, bypassing the gate’s trap.",
                        "consequences": []
                      }
                    }
                  }
                ]
              }
            ]
          },
          {
            "level": "Level2",
            "units": 4,
            "events": [
              {
                "caption": "Fallen Priest",
                "description": "He crawls on the floor, drooling black slime and chanting nonsense in a broken voice.",
                "actions": [
                  {
                    "caption": "Help him stand",
                    "executor": {
                      "Simple": {
                        "label": "He hisses and scuttles into the dark. You can’t truly aid him.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Perform a cleansing prayer",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "He regains clarity briefly, gifting you a healing scroll.",
                          "consequences": [
                            "HealHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He spits slime on you, but drops a small blessing.",
                          "consequences": [
                            "SmallDamageToHero",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "He rips at your face, babbling unholy curses.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Shadow Pulpit",
                "description": "A twisted pulpit stands in near darkness. A roaring shape flickers behind it.",
                "actions": [
                  {
                    "caption": "Charge straight ahead",
                    "executor": {
                      "Simple": {
                        "label": "The shadow claws you, but you drive it back.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Use a holy chant",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "The shadow recedes, leaving a faint glow behind.",
                          "consequences": [
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "It shrinks slightly but lashes your legs.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroLCK"
                          ]
                        },
                        "failure": {
                          "label": "Darkness engulfs you, pummeling you badly.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Blasphemous Scripture",
                "description": "A red-glowing tome on a ruined altar. The words shift eerily on the page.",
                "actions": [
                  {
                    "caption": "Read it for secrets",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You gain dark knowledge, but your mind holds steady.",
                          "consequences": [
                            "BonusToHeroINT",
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You learn some twisted spells, but it pains your head.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "The text burns your eyes. You howl in agony.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Burn the book",
                    "executor": {
                      "Simple": {
                        "label": "The tome shrieks as flames devour it. The altar cracks.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Bell Tower of Madness",
                "description": "A great bell tolls by itself. Each clang shakes your nerves.",
                "actions": [
                  {
                    "caption": "Climb up to stop it",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You silence the bell, strengthening your resolve.",
                          "consequences": [
                            "BonusToHeroSTA",
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "You halt it, but your body reels from the vibrations.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroSTA"
                          ]
                        },
                        "failure": {
                          "label": "You fall off the ladder, slamming into stone.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Endure the ringing",
                    "executor": {
                      "Simple": {
                        "label": "You wait, blood trickling from your ears. It eventually subsides.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Dark Altar Confrontation",
                "description": "A possessed High Priest stands at this last altar, chanting a monstrous litany.",
                "actions": [
                  {
                    "caption": "Interrupt with a holy relic",
                    "executor": {
                      "Simple": {
                        "label": "You brandish a relic, weakening him slightly. Foul energy crackles.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Challenge him in a mental duel",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "Your will overpowers his. He collapses, freed from evil.",
                          "consequences": [
                            "LvlUpAll"
                          ]
                        },
                        "partial_success": {
                          "label": "He wavers, blasting you with some vile force.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToAllINT"
                          ]
                        },
                        "failure": {
                          "label": "His demonic spirit invades your mind. You’re left howling.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        }
                      }
                    }
                  }
                ]
              }
            ]
          }
        ]
      }
    },
    {
      "name": "A Baron’s Bargain",
      "briefing": "Summoned again to the baron’s castle for a 'truce,' you suspect deeper treachery. Whispers say he sold his soul to a demon for unmatched power. Rally your courage and tread carefully.",
      "debriefing_success": "You endure the castle’s horrors. Though the demon’s shadow lingers, you’ve gained insight into his weakness. The baron cannot hide behind etiquette any longer.",
      "debriefing_failure": "You are battered, your allies lost or captured. The baron toys with you like a cat with a mouse. Muster your strength and return, if you can stand.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level2",
            "units": 5,
            "events": [
              {
                "caption": "Moat of Leeches",
                "description": "Instead of water, the moat writhes with colossal leeches eager for flesh.",
                "actions": [
                  {
                    "caption": "Swim across quickly",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "You slip through with minimal bites, hauling yourself out.",
                          "consequences": [
                            "BonusToHeroAGL",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Leeches latch on your legs, draining some blood before you escape.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "You flail, covered in blood-sucking leeches. Terrifying.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Look for a drawbridge",
                    "executor": {
                      "Simple": {
                        "label": "You find an old, creaky bridge and cross safely enough.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Demonically Possessed Butler",
                "description": "A stiff butler with glowing red eyes offers you a sinister bow.",
                "actions": [
                  {
                    "caption": "Accept his greeting",
                    "executor": {
                      "Simple": {
                        "label": "He shows you inside, his grin too wide to be human.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Try to exorcise him",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "He collapses, freed, handing you a hidden key from his jacket.",
                          "consequences": [
                            "BonusToHeroINT",
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "Black slime coughs from his mouth, splattering you.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "He flings you against the wall with inhuman force.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Hall of Mocking Portraits",
                "description": "Paintings of the baron’s ancestors come alive to ridicule your failures.",
                "actions": [
                  {
                    "caption": "Tear down the paintings",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "You shred them, coins clattering out from a hidden pocket.",
                          "consequences": [
                            "OnePotionToHero",
                            "BonusToHeroSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "Frames fall on your head, hurting yet revealing small treasure.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "You get tangled, the laughter grows, weakening your spirit.",
                          "consequences": [
                            "TraumaToHeroSTA"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore the insults",
                    "executor": {
                      "Simple": {
                        "label": "The echoing laughter follows you, but you persevere.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Cursed Armor Stand",
                "description": "A suit of armor springs to life as soon as you approach, brandishing a sword.",
                "actions": [
                  {
                    "caption": "Hold your ground",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "Your endurance outlasts it, and it collapses in pieces.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You endure its blows, but emerge bruised and battered.",
                          "consequences": [
                            "MediumDamageToHero",
                            "BonusToHeroSTA"
                          ]
                        },
                        "failure": {
                          "label": "It pounds you relentlessly before falling apart.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Run around it",
                    "executor": {
                      "Simple": {
                        "label": "You dodge the clumsy metal hulk and race onward.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Hidden Poison Wine",
                "description": "Fine-looking wine stands on a silver tray, but its sweet aroma seems suspect.",
                "actions": [
                  {
                    "caption": "Drink to show courage",
                    "executor": {
                      "Simple": {
                        "label": "Acidic poison scorches your throat. You barely hold it down.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Examine the wine",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "You detect and remove the toxin, salvaging a safe sip.",
                          "consequences": [
                            "BonusToHeroINT",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You identify the poison too late, suffering some harm.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "It’s too complex. You swallow a lethal dose.",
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
          },
          {
            "level": "Level3",
            "units": 2,
            "events": [
              {
                "caption": "Demon Pact Scroll",
                "description": "A glowing scroll details the baron’s deal with infernal forces. The letters crawl across the page.",
                "actions": [
                  {
                    "caption": "Read the contract",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "You learn the demon’s true name, granting power over it.",
                          "consequences": [
                            "BonusToHeroINT",
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You glean fragments of knowledge, but the script pains your mind.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "A vicious curse grips you, flooding your sleep with nightmares.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Destroy it",
                    "executor": {
                      "Simple": {
                        "label": "You burn the paper, hearing an unearthly shriek echo in the walls.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Baron’s Jealous Wife",
                "description": "She paces with hollow eyes, clutching a bloody dagger. Her voice drips with envy.",
                "actions": [
                  {
                    "caption": "Appeal to her ego",
                    "executor": {
                      "Simple": {
                        "label": "You flatter her. She lowers the dagger in confusion.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Knock the dagger away",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "You disarm her gracefully. She flees, eyes wide.",
                          "consequences": [
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "You grab the blade but cut your own hand in the scuffle.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "She slashes your arm then vanishes into the gloom.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Infernal Library",
                "description": "Books with drifting ghostly faces line the shelves, eager to consume unsuspecting readers.",
                "actions": [
                  {
                    "caption": "Search quickly for useful spells",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "You discover a potent incantation among the cursed volumes.",
                          "consequences": [
                            "BonusToHeroINT",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You grab a random spell but get clawed by possessed pages.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "The tomes scream, draining your soul’s vitality.",
                          "consequences": [
                            "TraumaToHeroLCK"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Torch the shelves",
                    "executor": {
                      "Simple": {
                        "label": "Spectral shrieks fill the hall as the library burns.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Bejeweled Demon Statue",
                "description": "A statue with ruby eyes glowing ominously. The air crackles with dark magic.",
                "actions": [
                  {
                    "caption": "Steal the ruby eyes",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "You pluck them easily, feeling luck surge in your veins.",
                          "consequences": [
                            "BonusToHeroLCK",
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You manage one gem, but the statue bites your hand.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroLCK"
                          ]
                        },
                        "failure": {
                          "label": "It clamps down, draining your lifeforce.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Pray to it ironically",
                    "executor": {
                      "Simple": {
                        "label": "Your mocking prayer goes unanswered, dread still hangs thickly.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Baron’s Personal Chambers",
                "description": "Sulfuric fumes fill his lavish room. He stands with eyes aflame, demon power coursing.",
                "actions": [
                  {
                    "caption": "Challenge him directly",
                    "executor": {
                      "Simple": {
                        "label": "A brutal struggle leaves you bloodied but alive… for now.",
                        "consequences": [
                          "MediumDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Use the demon name you learned",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "He recoils, losing much of his unholy strength.",
                          "consequences": [
                            "LvlUpAll"
                          ]
                        },
                        "partial_success": {
                          "label": "He staggers but claws at you in rage.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToAllINT"
                          ]
                        },
                        "failure": {
                          "label": "He laughs at your attempt and strikes you down harshly.",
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
        ]
      }
    },
    {
      "name": "The Last Stand",
      "briefing": "The baron merges fully with his demon, becoming a monstrous abomination. Flames devour farms, peasants scream. This is your final chance to stop him before the kingdom is lost forever.",
      "debriefing_success": "In a cataclysmic clash, you slay the demon-baron. The peasants celebrate in ragged relief. Though scarred by the horrors, you have freed the land, at least for now.",
      "debriefing_failure": "Your bones shatter under the demon-baron’s might. Hope dims in the realm. If any chance remains, you must gather strength and return for one last gamble.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level3",
            "units": 3,
            "events": [
              {
                "caption": "Smoldering Village",
                "description": "The baron’s flames reduced homes to ashes. Survivors wail for help.",
                "actions": [
                  {
                    "caption": "Rescue a child from debris",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "You lift the rubble and save the child, igniting hope.",
                          "consequences": [
                            "HealAll",
                            "BonusToHeroSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "You save the child but the collapse injures you.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "You fail to lift the timbers. The child’s cry fades forever.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Move on swiftly",
                    "executor": {
                      "Simple": {
                        "label": "Time is short. You abandon them to save your strength.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Ravaged Militia",
                "description": "Peasant fighters slump in defeat, pitchforks broken. They beg for leadership or salvation.",
                "actions": [
                  {
                    "caption": "Inspire them",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "They rally with renewed courage, prepared to aid you.",
                          "consequences": [
                            "LvlUpAll"
                          ]
                        },
                        "partial_success": {
                          "label": "They stand, wounded but determined. You bleed for this unity.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "They lose hope entirely and scatter into the wilderness.",
                          "consequences": [
                            "TraumaToAllLCK"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Leave them behind",
                    "executor": {
                      "Simple": {
                        "label": "You depart alone, ignoring their pleas.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Demon’s Miasma",
                "description": "A black cloud spreads over the ground, draining life on contact.",
                "actions": [
                  {
                    "caption": "Endure it with raw stamina",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "You push through, heart pounding, but spirit unbroken.",
                          "consequences": [
                            "BonusToHeroSTA",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Chest tightens, you cough blood but escape the worst.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroSTA"
                          ]
                        },
                        "failure": {
                          "label": "It seeps into your flesh, weakening your will to fight.",
                          "consequences": [
                            "TraumaToHeroSTA"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Try a magical wind",
                    "executor": {
                      "Simple": {
                        "label": "You conjure a gust, dispersing some of the cloud but harming your allies slightly.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Hellish Laughter",
                "description": "Demonic laughter echoes in your mind, mocking your determination.",
                "actions": [
                  {
                    "caption": "Mock the laughter",
                    "executor": {
                      "Simple": {
                        "label": "You laugh back in grim humor, bolstering your morale a little.",
                        "consequences": [
                          "HealHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Focus on mental fortitude",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "You steady your mind, laughter turned to your advantage.",
                          "consequences": [
                            "BonusToHeroINT",
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "Your composure wavers, but you regain partial control.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "You stammer foolishly. The demon’s mirth rattles your soul.",
                          "consequences": [
                            "TraumaToHeroLCK"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Mutated Warhorse",
                "description": "A horse twisted by demon energy. Its eyes glow red, mane spiked like razor wire.",
                "actions": [
                  {
                    "caption": "Approach calmly",
                    "executor": {
                      "Simple": {
                        "label": "You keep your distance. It snorts flames but does not charge.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Try to tame it",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "You mount it with a flourish, wrestling control of its fury.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "It nearly throws you, leaving your leg painfully twisted.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "It tramples you in a violent rage. Bones crack.",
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
          },
          {
            "level": "Level3",
            "units": 5,
            "events": [
              {
                "caption": "Tower of Screams",
                "description": "The demon-baron’s keep stands tall. Echoing shrieks ring from twisted windows.",
                "actions": [
                  {
                    "caption": "Charge inside",
                    "executor": {
                      "Simple": {
                        "label": "You dash in, ignoring the maddening cries from above.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Steady yourself",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "You steal your nerves and advance unwaveringly.",
                          "consequences": [
                            "BonusToHeroSTA",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You push through fear, collecting minor cuts in your haste.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroSTA"
                          ]
                        },
                        "failure": {
                          "label": "Dread paralyzes you, your spirit falters.",
                          "consequences": [
                            "TraumaToHeroLCK"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Hallway of Accusing Faces",
                "description": "Spectral peasants point fingers, blaming you for their suffering in life or death.",
                "actions": [
                  {
                    "caption": "Apologize sincerely",
                    "executor": {
                      "Simple": {
                        "label": "They wail softly, their shapes fading into the walls.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Resist guilt with reason",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "You dispel their illusions, standing firm in your purpose.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "They fade somewhat, but your conscience still aches.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "They devour your resolve, leaving you drained.",
                          "consequences": [
                            "TraumaToHeroSTA"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Bloody Banquet Revisited",
                "description": "A horrifying echo of the baron’s feast appears before you, servants turned undead.",
                "actions": [
                  {
                    "caption": "Taste the dish ironically",
                    "executor": {
                      "Simple": {
                        "label": "Rotten flavors surge your anger but nothing else.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try to purify the feast",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "You dissolve the evil magic, gaining renewed power.",
                          "consequences": [
                            "LvlUpAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You cleanse part of it, but poisonous remains damage you.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToAllINT"
                          ]
                        },
                        "failure": {
                          "label": "The foul meal fuses with you, racking your body in agony.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "The Demon-Baron Appears",
                "description": "He lumbers forth, a grotesque fusion of horns and noble garb. Each footstep cracks the floor.",
                "actions": [
                  {
                    "caption": "Attack in a frenzy",
                    "executor": {
                      "Simple": {
                        "label": "You trade savage blows, soaking the hall in blood.",
                        "consequences": [
                          "MediumDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Exploit the demon's name",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "He howls as your words slice his infernal bond.",
                          "consequences": [
                            "BonusToAllINT",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "His power dims slightly before he sinks fangs into your shoulder.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToAllINT"
                          ]
                        },
                        "failure": {
                          "label": "Your incantation fails and he backhands you viciously.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Final Strike",
                "description": "The demon-baron staggers, black flames raging around his broken form. End him now.",
                "actions": [
                  {
                    "caption": "Gather all your might",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "Your final blow pierces his cursed heart, banishing the demon.",
                          "consequences": [
                            "LvlUpAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You land a brutal hit, but dark flames scorch you.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "He disarms you easily and impales your chest, devastating you.",
                          "consequences": [
                            "TraumaToHeroSTA"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Cast a sealing spell",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 18
                          }
                        },
                        "success": {
                          "label": "Magical runes clamp down on his spirit, liberating the kingdom.",
                          "consequences": [
                            "LvlUpAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You seal him shakily but collapse from backlash.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "Your spell backfires violently, leaving you helpless at his mercy.",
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
        ]
      }
    }
  ]
}
"#;