pub const DARKEST_AGE: &'static str = r#"
{
  "name": "Darkest Age",
  "description": "\nA grim kingdom under endless greed and misery. The King’s promises to peasants are empty, and everyone pays in blood. You are forced to serve the crown, crushing rebellions and strange horrors. No one knows if true justice will be born or destroyed in these lands. Enter the Darkest Age, where laughter is bitter, and the poor suffer most.\n",
  "ending": "\nThe realm stands quieter now, soaked in blood and tears. Your deeds kept the King on his shaky throne, while peasants starve or lie dead in the fields. He rewards your services with hollow titles and a few coins. The land remains bleak, and the future offers little hope. Even victory here tastes like defeat.\n",
  "missions": [
    {
      "name": "Bleak Harvest",
      "briefing": "The baron demands more grain from starving peasants. They set their own fields on fire, preferring ashes to more taxes. The King orders you to restore order, by buttering up the baron or butchering the riots—your choice.",
      "debriefing_success": "The peasant riot is crushed and the baron happily collects his grains. Smoke covers the fields, while the King smiles upon your loyal service.",
      "debriefing_failure": "The peasants overpowered or outsmarted you. The baron fumes at your failure. You can rally new forces and try again when you are ready.",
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
                "caption": "Smell of Burning Hay",
                "description": "Peasants set the haystacks on fire to halt your advance and hide their tracks.",
                "actions": [
                  {
                    "caption": "March right through the flames.",
                    "executor": {
                      "Simple": {
                        "label": "You charge bravely but get singed. The flames hurt your group.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Toss aside the flaming hay.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 7,
                            "partial_success": 3
                          },
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You clear the flaming piles and find hidden coins.",
                          "consequences": [
                            "OnePotionToHero",
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You remove some hay but suffer minor burns. Your muscles tense with anger.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToAllSTR"
                          ]
                        },
                        "failure": {
                          "label": "The hay falls on you, setting your clothes on fire.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Circle around the burning field.",
                    "executor": {
                      "Simple": {
                        "label": "You avoid the flames entirely. Takes more time but no harm done.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Desperate Mother",
                "description": "A thin mother pleads you not to kill her rebel sons. She offers her last hen to spare their lives.",
                "actions": [
                  {
                    "caption": "Accept the hen and ignore her sons.",
                    "executor": {
                      "Simple": {
                        "label": "You take the hen for your meal. The mother’s relief is pathetic but genuine.",
                        "consequences": [
                          "OnePotionToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Refuse her plea and attack at once.",
                    "executor": {
                      "Simple": {
                        "label": "Her sons are butchered in a bloody skirmish. You suffer minor wounds.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try your luck in avoiding a fight.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 7,
                            "partial_success": 3
                          }
                        },
                        "success": {
                          "label": "By sheer luck you find a hidden vegetable patch, and no one is hurt.",
                          "consequences": [
                            "HealAll",
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You get some stale vegetables but your luck is tainted by the mother’s wails.",
                          "consequences": [
                            "HealHero",
                            "TraumaToHeroLCK"
                          ]
                        },
                        "failure": {
                          "label": "The mother curses you, your fortune darkens.",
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
                "caption": "Tax Collector's Corpses",
                "description": "Two crooked tax collectors lie dismembered. The peasants left the rotting bodies as a warning.",
                "actions": [
                  {
                    "caption": "Search their remains for coins.",
                    "executor": {
                      "Simple": {
                        "label": "You rummage through guts and find a few coins.",
                        "consequences": [
                          "BonusToHeroLCK"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Avoid hidden traps around the bodies.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 7,
                            "partial_success": 3
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You deftly disarm the traps and loot safely.",
                          "consequences": [
                            "CoupleOfPotionsToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You miss one trap, getting wounded but still grabbing some loot.",
                          "consequences": [
                            "SmallDamageToHero",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "A spiked pit opens under you. Terrible injuries follow.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Leave the corpses untouched.",
                    "executor": {
                      "Simple": {
                        "label": "You keep your distance. The crows feast on them.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Free Booze",
                "description": "A group of drunken peasants share a barrel of sour ale, claiming to want ‘friendly talks.’",
                "actions": [
                  {
                    "caption": "Drink with them.",
                    "executor": {
                      "Simple": {
                        "label": "You gulp the foul ale, it burns your throat. They laugh.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Outdrink the peasants.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": {
                            "success": 7,
                            "partial_success": 3
                          },
                          "lck": null
                        },
                        "success": {
                          "label": "You keep drinking until the peasants pass out, impressed by your stamina.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToAllSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "You feel sick, but they respect your effort. You get some supplies.",
                          "consequences": [
                            "SmallDamageToAll",
                            "OnePotionToAll"
                          ]
                        },
                        "failure": {
                          "label": "You collapse from too much ale. They rob your camp.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Refuse the 'hospitality'.",
                    "executor": {
                      "Simple": {
                        "label": "You march on, ignoring their drunken calls.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "The Baron's Scribe",
                "description": "A trembling scribe with broken eyeglasses offers to change official logs in your favor.",
                "actions": [
                  {
                    "caption": "Force her to rewrite the records.",
                    "executor": {
                      "Simple": {
                        "label": "She forges flattering reports for you. The baron is happy.",
                        "consequences": [
                          "BonusToHeroINT"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Correct her grammar personally.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 7,
                            "partial_success": 3
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You elegantly fix the records, proving your wisdom.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "Your corrections cause confusion. You gain a small insight but also chaos.",
                          "consequences": [
                            "BonusToHeroINT",
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "Your scribbles are worse than her writing. The King sees your folly.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Leave her alone.",
                    "executor": {
                      "Simple": {
                        "label": "No advantage gained. She remains shaken.",
                        "consequences": []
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
      "name": "Night of the Bloated Tax Agents",
      "briefing": "Obese tax collectors feast on every morsel they find. They rob peasants and devour entire meals. The King wants them stopped or controlled before they bankrupt the realm.",
      "debriefing_success": "You slew the monstrous tax agents in a gruesome farce. The peasants are relieved for a moment, until the next wave of taxes.",
      "debriefing_failure": "The tax agents remain fat with stolen goods. The King is displeased, but you can attempt to overthrow them again later.",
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
                "caption": "Grotesque Banquet",
                "description": "The swollen collectors lounge at a huge table, belching and ignoring your arrival.",
                "actions": [
                  {
                    "caption": "Flip the table in anger.",
                    "executor": {
                      "Simple": {
                        "label": "Food flies everywhere. The tax agents snarl at you.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Heave the massive table aside.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 12,
                            "partial_success": 6
                          },
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You fling the table easily, shocking the agents.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToAllSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "You tip it half over, causing a messy brawl.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "You fail to move it; they laugh and throw scraps at you.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Sneak past and ignore the feast.",
                    "executor": {
                      "Simple": {
                        "label": "You leave them chewing greedily. No direct gain.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Drunken Overseers",
                "description": "Tax overseers gulp wine stolen from peasants, throwing a loud party.",
                "actions": [
                  {
                    "caption": "Sing a rude song about the King with them.",
                    "executor": {
                      "Simple": {
                        "label": "They laugh, but your throat burns from cheap wine.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "A fancy dance to distract them.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Your graceful moves impress them, and they pass out from joy.",
                          "consequences": [
                            "LvlUpAll",
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "Your dance is clumsy, but they laugh and let you be.",
                          "consequences": [
                            "BonusToAllLCK",
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "You step on an overseer’s foot. Fighting breaks out.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Attack them outright.",
                    "executor": {
                      "Simple": {
                        "label": "You break up their party by force, suffering some resistance.",
                        "consequences": [
                          "MediumDamageToHero"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Peasant Revolt in the Cellar",
                "description": "A small band of peasants hides below, planning to strike if you appear weak.",
                "actions": [
                  {
                    "caption": "Promise them help, but lie.",
                    "executor": {
                      "Simple": {
                        "label": "They trust you for now, whispering hopes of freedom. You feel a twinge of guilt.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Convince them with cunning words.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You spin a clever lie, so they hold off their revolt.",
                          "consequences": [
                            "BonusToHeroINT",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "They doubt you, but still stand down with caution.",
                          "consequences": [
                            "SmallDamageToAll",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "They see through your trick and attack. You are badly hurt.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Slaughter them preemptively.",
                    "executor": {
                      "Simple": {
                        "label": "You paint the cellar red. No revolt will happen.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Stolen Treasury",
                "description": "You find a locked vault of gold taken from poor villages. A heavy door blocks you.",
                "actions": [
                  {
                    "caption": "Break the door by force.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 12,
                            "partial_success": 6
                          },
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You smash the door, claiming the gold inside.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "You make a hole, grabbing some gold but hurting yourself.",
                          "consequences": [
                            "OnePotionToAll",
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "The door remains unyielding, mocking your strength.",
                          "consequences": [
                            "TraumaToHeroSTR"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore the vault as a possible trap.",
                    "executor": {
                      "Simple": {
                        "label": "You leave the treasury untouched. No risk, no gain.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Try to pick the lock carefully.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Your cunning opens the lock. Gold and goods are yours.",
                          "consequences": [
                            "CoupleOfPotionsToHero",
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You jam the lock but recover some coins. Your mind reels.",
                          "consequences": [
                            "OnePotionToHero",
                            "TraumaToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "A magic trap explodes in your face.",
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
                "caption": "King's Arrogant Messenger",
                "description": "A royal messenger arrives, demanding more money. He sees the peasants' misery but remains unmoved.",
                "actions": [
                  {
                    "caption": "Swear obedience to the King.",
                    "executor": {
                      "Simple": {
                        "label": "You bow low. He scoffs and rides away.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Try to trick him with extravagant lies.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "He believes your story of hidden riches. He leaves to chase them.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToAllLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "He half-trusts you and still demands some gold. You pay in blood.",
                          "consequences": [
                            "OnePotionToHero",
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "He sees your bluff. He reports you to the King.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Mock him loudly.",
                    "executor": {
                      "Simple": {
                        "label": "He writes a severe complaint about your insolence.",
                        "consequences": [
                          "TraumaToHeroLCK"
                        ]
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
      "name": "Carnival of Filth",
      "briefing": "Strange clowns and jesters roam a traveling carnival, luring soldiers and then butchering them in twisted games. The King wants their vile show ended. Expect illusions, mania, and blood.",
      "debriefing_success": "The carnival’s chaotic laughter is silenced. Torn costumes and shattered tents remain, as you show the King you can crush any bizarre uprising.",
      "debriefing_failure": "Their twisted pranks and illusions got the best of you. The King threatens to brand you a traitor unless you retry and destroy the carnival.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level3",
            "units": 4,
            "events": [
              {
                "caption": "Clown's Maze",
                "description": "Painted clowns leap from corners, juggling knives with glee.",
                "actions": [
                  {
                    "caption": "Charge in, ignoring the illusions.",
                    "executor": {
                      "Simple": {
                        "label": "You slash your way through squeaking noses and painted smiles.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Dodge every knife throw.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 16,
                            "partial_success": 10
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You effortlessly avoid harm, leaving clowns confused.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToAllAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "You evade most blades, but one catches your arm.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "You stumble on a banana peel, then get stabbed.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Laugh back at them.",
                    "executor": {
                      "Simple": {
                        "label": "Your mock laughter rattles a few clowns. One flees, leaving a potion behind.",
                        "consequences": [
                          "OnePotionToHero"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "The Acrobat's Rope",
                "description": "A scorching stage with a tightrope overhead. A chest of goodies sits at the far end.",
                "actions": [
                  {
                    "caption": "Cross the rope carefully.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 16,
                            "partial_success": 10
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You glide across and snatch the chest.",
                          "consequences": [
                            "LvlUpHero",
                            "CoupleOfPotionsToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You slip but hold on, securing a minor prize.",
                          "consequences": [
                            "SmallDamageToHero",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "You plunge into the flames below. Agony.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Cut the rope entirely.",
                    "executor": {
                      "Simple": {
                        "label": "The rope falls, and so does any chance for treasure. But you are safe.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Devise a safer method.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 16,
                            "partial_success": 10
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You cleverly navigate from below, reaching the chest intact.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "Your half-baked plan works, but you get singed by fire.",
                          "consequences": [
                            "SmallDamageToAll",
                            "OnePotionToAll"
                          ]
                        },
                        "failure": {
                          "label": "Your attempt fails. The chest explodes in the flames, harming everyone.",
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
                "caption": "Bearded Fortune Teller",
                "description": "A mysterious woman claims to foresee your future—for a modest fee.",
                "actions": [
                  {
                    "caption": "Pay in cheap coins for a reading.",
                    "executor": {
                      "Simple": {
                        "label": "She sees your trickery, gives vague fortunes with no value.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Trust in luck and ask her to reveal secrets.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 16,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "Her visions reveal key weaknesses of your foes.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToAllLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "You get cryptic hints, and a small mishap occurs.",
                          "consequences": [
                            "BonusToHeroLCK",
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "She curses you for deception, draining your fortune.",
                          "consequences": [
                            "TraumaToHeroLCK"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Threaten her to speak or die.",
                    "executor": {
                      "Simple": {
                        "label": "She trembles and mutters questionable secrets. You feel powerful.",
                        "consequences": [
                          "BonusToAllSTR"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Jester's Deadly Prank",
                "description": "A fool in bells poses a riddle. Wrong answers trigger hidden traps.",
                "actions": [
                  {
                    "caption": "Solve the riddle with intellect.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 16,
                            "partial_success": 10
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Your wit is flawless. The jester bows and reveals secret potions.",
                          "consequences": [
                            "CoupleOfPotionsToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You guess half correctly, a small trap goes off.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "You fail spectacularly. Traps slice into your group.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Kill the jester outright.",
                    "executor": {
                      "Simple": {
                        "label": "No riddles, no answers. You get nothing extra.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Evade traps without solving the riddle.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 16,
                            "partial_success": 10
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You zip around the contraptions, finishing the jester easily.",
                          "consequences": [
                            "LvlUpAll",
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You dodge most spikes but still get a small wound.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "You tumble into the sharp devices, screaming in pain.",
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
                "caption": "Mad Fire-Eater",
                "description": "A performer breathes raging flames, setting the carnival stands ablaze.",
                "actions": [
                  {
                    "caption": "Shoot him from a distance.",
                    "executor": {
                      "Simple": {
                        "label": "He falls in a burst of fire. Some sparks catch you, but minimal damage.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Charge through flames.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": {
                            "success": 16,
                            "partial_success": 10
                          },
                          "lck": null
                        },
                        "success": {
                          "label": "You endure the heat, subduing him with brute force.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToAllSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "Flames scorch parts of you, but you defeat him.",
                          "consequences": [
                            "MediumDamageToAll",
                            "OnePotionToAll"
                          ]
                        },
                        "failure": {
                          "label": "You lose consciousness from the heat. Supplies burned.",
                          "consequences": [
                            "TraumaToAllSTA"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Douse the flames with stolen water.",
                    "executor": {
                      "Simple": {
                        "label": "The fire recedes, but peasants curse you for seizing their water.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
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
      "name": "The Duke's War Machines",
      "briefing": "A cunning Duke has built mechanical horrors using forced peasant labor. The King wants them tested or sabotaged before they become a threat to his power.",
      "debriefing_success": "You smashed the Duke’s monstrous inventions. Freed or killed the peasants locked within, and left the Duke cursing his own genius.",
      "debriefing_failure": "The war machines ground you down or drove you away. The Duke gloats, but the King demands another attempt soon.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level3",
            "units": 4,
            "events": [
              {
                "caption": "Gear-Filled Courtyard",
                "description": "Rusty cogs litter the yard. An unfinished machine stands guard, rattling ominously.",
                "actions": [
                  {
                    "caption": "Kick a few gears around.",
                    "executor": {
                      "Simple": {
                        "label": "They roll noisily, alerting a guard who strikes you.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Smash the prototype with brute force.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 18,
                            "partial_success": 12
                          },
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You destroy it easily, metal shards flying.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToHeroSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "You dent it, but draw attention from the guard.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "Your swing bounces off, leaving you embarrassed.",
                          "consequences": [
                            "TraumaToHeroSTR"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Quietly bypass the courtyard.",
                    "executor": {
                      "Simple": {
                        "label": "No confrontation, no progress. The machine remains.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Orphan-Fueled Engine",
                "description": "Disturbing gears spin, powered by terrified children forced to turn them. Their hollow eyes watch you approach.",
                "actions": [
                  {
                    "caption": "Offer them a kind word, then leave.",
                    "executor": {
                      "Simple": {
                        "label": "They keep turning the wheel, no one is saved. Your conscience aches.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Sabotage the machine’s core.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 18,
                            "partial_success": 12
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Your careful sabotage destroys the engine, freeing the children.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You damage it, but cause a small blast that hits you.",
                          "consequences": [
                            "SmallDamageToHero",
                            "TraumaToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "You trigger an alarm, and the children remain enslaved.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Stop the machine by killing the children inside.",
                    "executor": {
                      "Simple": {
                        "label": "The gears halt with screams, but you pay a heavy moral price.",
                        "consequences": [
                          "CriticalDamageToHero"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "The Duke's Overseer",
                "description": "A cruel overseer whips peasants shoveling coal into the furnace. He cackles with delight at their pain.",
                "actions": [
                  {
                    "caption": "Toss him into the furnace.",
                    "executor": {
                      "Simple": {
                        "label": "He burns alive. Peasants briefly cheer your brutality.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Dodge his whip and knock him out.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 18,
                            "partial_success": 12
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You disarm him gracefully. He collapses, unconscious.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToAllAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "He whips you once, but you still overpower him.",
                          "consequences": [
                            "MediumDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "His whip cracks your pride. You suffer a nasty wound.",
                          "consequences": [
                            "TraumaToHeroAGL"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Bribe him to rest the peasants.",
                    "executor": {
                      "Simple": {
                        "label": "He takes your money, lazily ceases the whipping.",
                        "consequences": [
                          "OnePotionToHero"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Hidden Explosives",
                "description": "Barrels of black powder are stored for fueling or trapping intruders. A deadly temptation.",
                "actions": [
                  {
                    "caption": "Light the barrels to damage the machines.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 18,
                            "partial_success": 12
                          }
                        },
                        "success": {
                          "label": "A perfect timed blast. War machines crumble.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToAllLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "They explode quicker than planned, burning you too.",
                          "consequences": [
                            "MediumDamageToAll",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "You blow yourself up in a clumsy attempt.",
                          "consequences": [
                            "TraumaToAllLCK"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore the barrels to avoid risk.",
                    "executor": {
                      "Simple": {
                        "label": "No explosion, no sabotage. Machines remain a threat.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Dismantle the powder carefully.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 18,
                            "partial_success": 12
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You harvest the powder safely for your own use.",
                          "consequences": [
                            "LvlUpAll",
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You gather some powder, but a small blast injures you.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "A giant explosion engulfs you.",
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
                "caption": "Moaning Peasant Chorus",
                "description": "Exhausted peasants sing forced praises to the Duke while working the machine’s levers.",
                "actions": [
                  {
                    "caption": "Mock their off-key singing.",
                    "executor": {
                      "Simple": {
                        "label": "They glare at you, but continue. You leave unscathed, if unimpressed.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Endure the gloom and try to free them.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": {
                            "success": 18,
                            "partial_success": 12
                          },
                          "lck": null
                        },
                        "success": {
                          "label": "You rescue the peasants from the machine, showing great stamina.",
                          "consequences": [
                            "LvlUpHero",
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You free some, but the gears claim others.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToAllSTA"
                          ]
                        },
                        "failure": {
                          "label": "You faint, choking in the foul air. The chorus continues bleakly.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Slaughter them to end the racket.",
                    "executor": {
                      "Simple": {
                        "label": "The singing stops forever. A new chill creeps into your heart.",
                        "consequences": [
                          "TraumaToHeroSTR"
                        ]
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
      "name": "Feast of Eternal Night",
      "briefing": "The King’s final banquet draws undead nobles from across the land. They feast on rotten dishes and mock mortal life. You must ensure the crown’s dominion—even if it leads to more carnage.",
      "debriefing_success": "You ended the unholy banquet with steel and wit. The King grudgingly rewards you, and the undead scatter into shadows. The land remains steeped in sorrow.",
      "debriefing_failure": "The undead overwhelmed you or forced your retreat. The King demands another attempt, or your head will roll next.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level3",
            "units": 5,
            "events": [
              {
                "caption": "Ghoul Musicians",
                "description": "A band of undead lords plays eerie tunes that unsettle your troops.",
                "actions": [
                  {
                    "caption": "Destroy their instruments outright.",
                    "executor": {
                      "Simple": {
                        "label": "You shatter drums and lutes. They hiss, and you take a slight wound.",
                        "consequences": [
                          "SmallDamageToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Counter their cursed melody with logic.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 20,
                            "partial_success": 14
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You unravel the magical notes, silencing the haunting music.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You disrupt some notes, but a lingering echo hurts everyone slightly.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroLCK"
                          ]
                        },
                        "failure": {
                          "label": "The music drives you mad. You lose your wits.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Just cover your ears and wait.",
                    "executor": {
                      "Simple": {
                        "label": "Those dreadful tunes keep playing, eventually stopping. No benefit gained.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Blood-Crusted Dining Hall",
                "description": "Undead barons gorge on rancid meat in a grand hall, ignoring your presence for now.",
                "actions": [
                  {
                    "caption": "Charge them before they stand.",
                    "executor": {
                      "Simple": {
                        "label": "You hack them apart in a brutal rush, suffering some damage.",
                        "consequences": [
                          "MediumDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Weave between them swiftly.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 20,
                            "partial_success": 14
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You elegantly slice each baron’s head off. A quick, graceful kill.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToAllAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "You finish most of them, but one lands a nasty bite.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "failure": {
                          "label": "You slip on gore and the undead tear into you.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Wait until their meal ends.",
                    "executor": {
                      "Simple": {
                        "label": "They finish eating and then attack you. You lose an element of surprise.",
                        "consequences": [
                          "SmallDamageToAll"
                        ]
                      }
                    }
                  }
                ]
              },
              {
                "caption": "The Laughing Duchess",
                "description": "An undead Duchess sips black wine on a balcony, mocking your mortal shell.",
                "actions": [
                  {
                    "caption": "Use luck to topple her.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 20,
                            "partial_success": 14
                          }
                        },
                        "success": {
                          "label": "She loses balance and crashes with her wine. You stand triumphant.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "She staggers, but curses you in rage. You’re slightly hurt.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroLCK"
                          ]
                        },
                        "failure": {
                          "label": "Her laughter fills the hall. Dark magic strikes your luck.",
                          "consequences": [
                            "TraumaToHeroLCK"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Hurl cutting insults at her high-born vanity.",
                    "executor": {
                      "Simple": {
                        "label": "She glares but you keep a safe distance. No real gain or harm.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Crush her with raw strength.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 20,
                            "partial_success": 14
                          },
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Your blow shatters her undead form instantly.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToHeroSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "You injure her, but she claws your arm in return.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "Your strike misses. You stumble, harming yourself.",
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
                "caption": "Royal Necromancer",
                "description": "A twisted wizard stands at the dais, raising fallen knights as zombies to protect the King’s feast.",
                "actions": [
                  {
                    "caption": "Counter his spells with your own intellect.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 20,
                            "partial_success": 14
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Your spell incinerates the undead knights in a flash.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You only exorcise half the knights. The rest shuffle in to attack you.",
                          "consequences": [
                            "SmallDamageToAll",
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "Your attempt backfires. More zombies rise, injuring you badly.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Rush him with a blade.",
                    "executor": {
                      "Simple": {
                        "label": "You cut him down but his undead minions scratch you.",
                        "consequences": [
                          "MediumDamageToAll"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Dodge around the zombies to strike from behind.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 20,
                            "partial_success": 14
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You move too fast for his chanting, slicing him from behind.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "You nearly succeed but a zombie grazes you.",
                          "consequences": [
                            "SmallDamageToHero",
                            "OnePotionToHero"
                          ]
                        },
                        "failure": {
                          "label": "You trip on corpses, letting the necromancer curse you.",
                          "consequences": [
                            "TraumaToHeroAGL"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "The King's Hollow Throne",
                "description": "The King watches from a grand seat made of old bone and gold. He beckons you forward, bored yet curious.",
                "actions": [
                  {
                    "caption": "Kneel and flatter him.",
                    "executor": {
                      "Simple": {
                        "label": "He waves you away, uninterested, but you avoid trouble for now.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Wrench away the throne with brute force.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 20,
                            "partial_success": 14
                          },
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You uproot the King’s seat, showing your sheer might.",
                          "consequences": [
                            "LvlUpAll",
                            "BonusToAllSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "You shake the throne. He rises and slashes at you in annoyance.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroSTR"
                          ]
                        },
                        "failure": {
                          "label": "He remains seated in triumph while you hurt yourself straining.",
                          "consequences": [
                            "TraumaToHeroSTR"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Outwit him with cunning flattery.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 20,
                            "partial_success": 14
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "He believes your honeyed words, granting you favor… for now.",
                          "consequences": [
                            "LvlUpHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He suspects a trick but is mildly amused, stalling his wrath.",
                          "consequences": [
                            "OnePotionToAll",
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "He sees your scheme. A cruel magic bolt strikes you.",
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
    }
  ]
}
"#;