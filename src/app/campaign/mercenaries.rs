pub const MERCENARIES: &'static str = r#"
{
  "name": "Mercenaries",
  "description": "In this cruel land, gold decides who lives and who starves. You and your ragtag companions are hired blades—cheap tools of barons who care little for your future. Blood, gossip, and absurd demands await you. These lords grin while peasants cry, and you stand in the middle with your rusty sword and hungry belly. Will you grasp some coins or end face-down in the mud?",
  "ending": "Your journey ends in a swirl of mud, blood, and mocking nobles. Perhaps you earned a coin or two, though gloom still covers this bleak realm. The rich keep feasting, and the poor keep begging, but your fate is yours alone. Maybe you rest in peace now… or prepare for the next absurdly miserable contract.",
  "missions": [
    {
      "name": "Poor Beginnings",
      "briefing": "Time to start your dirty job. The baron’s men laugh at you, but pay you a few coins. You must slay local beasts or die trying.",
      "debriefing_success": "You manage to survive these filth-ridden lands. The baron tosses you stale bread, pleased enough with your bloody work.",
      "debriefing_failure": "Failure greets you. The baron’s guards spit at your feet. Still, you can try this mission again later, if you dare.",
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
              },
              {
                "caption": "Beggar’s Lament",
                "description": "A poor man begs for coin, ignoring your own poverty.",
                "actions": [
                  {
                    "caption": "Give him a coin",
                    "executor": {
                      "Simple": {
                        "label": "He thanks you, but your purse is lighter.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Kick him away",
                    "executor": {
                      "Simple": {
                        "label": "He curses you, but you remain unhurt.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Drunk Noble",
                "description": "A noble, stinking of wine, blocks your path, mocking your poor armor.",
                "actions": [
                  {
                    "caption": "Threaten him with your blade",
                    "executor": {
                      "Simple": {
                        "label": "He runs in fear, leaving some coins behind.",
                        "consequences": [
                          "OnePotionToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Ask politely for passage",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Your words make him feel shame. He gives you a bottle as apology.",
                          "consequences": [
                            "OnePotionToHero",
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He insults you. You only get a small coin.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "He mocks your grammar and slaps your face.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        }
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Bloodied Scarecrow",
                "description": "It stands in the field, dripping with old blood. Maybe someone’s sick prank.",
                "actions": [
                  {
                    "caption": "Set it on fire",
                    "executor": {
                      "Simple": {
                        "label": "The field lights up. Farmers will be angry.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Examine it carefully",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You find hidden gold inside the straw.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You prick your finger on a hidden spike.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "The spike cuts deep. You bleed badly.",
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
                "caption": "Dead Chicken",
                "description": "Its head is missing. Flies swarm around. A sad sign of life here.",
                "actions": [
                  {
                    "caption": "Ignore it",
                    "executor": {
                      "Simple": {
                        "label": "You move on, your stomach grumbles.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Cook it anyway",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "int": null,
                          "lck": null
                        },
                        "success": {
                          "label": "It tastes horrible, but fills your belly. You feel a bit stronger.",
                          "consequences": [
                            "HealHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You eat a small piece. You feel uneasy.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You get terrible food poisoning. You collapse in pain.",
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
            "level": "Level1",
            "units": 4,
            "events": [
              {
                "caption": "Trash Pile",
                "description": "A mountain of smelly waste. You think about loot inside.",
                "actions": [
                  {
                    "caption": "Search it",
                    "executor": {
                      "Simple": {
                        "label": "You find worthless junk. Your fingers smell.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Dig deeper",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null
                        },
                        "success": {
                          "label": "You find a hidden coin bag! Lucky day.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Rubbish, but no bites. You just waste time.",
                          "consequences": []
                        },
                        "failure": {
                          "label": "A rat nest attacks your hand. You bleed.",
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
                "caption": "Dead Minstrel",
                "description": "A bard lies face down. His lute is cracked, and his fancy clothes are bloody.",
                "actions": [
                  {
                    "caption": "Loot the lute",
                    "executor": {
                      "Simple": {
                        "label": "It's broken. You get only splinters.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Check if he's alive",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "int": null,
                          "lck": null
                        },
                        "success": {
                          "label": "He breathes faintly. He gives you a healing word.",
                          "consequences": [
                            "HealHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He dies in your arms. You feel shock.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He curses you weakly! Then dies. You feel ill.",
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
                "caption": "Crying Widow",
                "description": "She kneels beside a small grave, tears mixing with mud.",
                "actions": [
                  {
                    "caption": "Comfort her",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "She gives you dry bread in thanks.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "She keeps sobbing. You waste time and feel awkward.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "She grabs your collar angrily. You slip and hurt your knee.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore her",
                    "executor": {
                      "Simple": {
                        "label": "Her wail echoes behind you. You feel a bit guilty.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Bloodstained Barrel",
                "description": "A broken barrel stands beside the road, drips of red fluid on the ground.",
                "actions": [
                  {
                    "caption": "Open it carefully",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "Inside is some old ale. You grin at your luck.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "The barrel tips. You cut your finger.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You knock it over. The gore soaks the ground. It's disgusting.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Leave it",
                    "executor": {
                      "Simple": {
                        "label": "No time for smelly barrels.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Torn Cloak",
                "description": "A ragged cloak hangs on a fence, maybe left by a fleeing traveler.",
                "actions": [
                  {
                    "caption": "Wear it",
                    "executor": {
                      "Simple": {
                        "label": "It is stinky, but maybe it brings luck.",
                        "consequences": [
                          "BonusToHeroLCK"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Burn it",
                    "executor": {
                      "Simple": {
                        "label": "Cloak turns to ash. You walk away with cold shoulders.",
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
            "units": 2,
            "events": [
              {
                "caption": "Starving Dog",
                "description": "A skinny dog with sad eyes watches your every move.",
                "actions": [
                  {
                    "caption": "Give it scraps",
                    "executor": {
                      "Simple": {
                        "label": "It wags its tail and follows you briefly. You find some hope.",
                        "consequences": [
                          "OnePotionToHero"
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Kick it away",
                    "executor": {
                      "Simple": {
                        "label": "You hear a sad yelp. The dog flees, you remain unbothered.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Arrogant Guard",
                "description": "He stands tall in battered armor, demanding respect or coin.",
                "actions": [
                  {
                    "caption": "Bribe him",
                    "executor": {
                      "Simple": {
                        "label": "He gives a smug grin and pockets your coin.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Challenge him",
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
                          "label": "He falls flat. You show your might.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "A rough brawl. You both bleed. But you stand tall.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He slams your head with a metal glove. You see stars.",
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
                "caption": "Dead Merchant",
                "description": "A wealthy man lies next to an overturned cart. Arrows pepper his back.",
                "actions": [
                  {
                    "caption": "Loot cart",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null
                        },
                        "success": {
                          "label": "You find a secret stash of potions.",
                          "consequences": [
                            "CoupleOfPotionsToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Only stale bread. You get a bruise rummaging around.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "A hidden trap arrow strikes you hard.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Respect the dead",
                    "executor": {
                      "Simple": {
                        "label": "You say a quick prayer and leave him in peace.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Rusty Trap",
                "description": "A steel trap in the grass, full of dried blood and rust.",
                "actions": [
                  {
                    "caption": "Disarm it",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "You manage to dismantle it. A small triumph.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "It snaps on your glove, minor cut. You pull free.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "It slams on your leg. You scream in pain.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Just jump over it",
                    "executor": {
                      "Simple": {
                        "label": "You leap over the trap safely.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Moaning Wind",
                "description": "The wind here sounds like a dying voice. It chills your bones.",
                "actions": [
                  {
                    "caption": "Listen closely",
                    "executor": {
                      "Simple": {
                        "label": "Nothing but the old wind. You shiver, then move on.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Call out to spirits",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 7,
                            "partial_success": 4
                          },
                          "str": null,
                          "agl": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": {
                          "label": "A ghostly whisper guides you, granting knowledge.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You hear a faint cry. Your head throbs.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "Dark voices fill your ears. Your party shares the pain.",
                          "consequences": [
                            "MediumDamageToAll"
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
      "name": "Blood and Lepers",
      "briefing": "Now the baron orders you to guard a filthy hospital. The people are poor, but the baron wants them taxed. Misery spills everywhere.",
      "debriefing_success": "You kept the sick from open revolt. The baron pockets more coin. He grants you a few crumbs.",
      "debriefing_failure": "You fail. The ill roam the streets in anger. The baron fumes at your weakness. You may try this mission again later.",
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
                "caption": "Leaky Roof",
                "description": "Rain pours through holes in the hospital roof, drenching sick patients.",
                "actions": [
                  {
                    "caption": "Try to fix with planks",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "The roof holds. You keep them drier.",
                          "consequences": [
                            "BonusToHeroSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "You slip and injure your finger, but reduce leaks.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "Board collapses, you crash into coughing mobs.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Just let them suffer",
                    "executor": {
                      "Simple": {
                        "label": "They cough and glare, but you stay dry.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Tax Collector Crash",
                "description": "A collector tries to seize a poor man’s bed for unpaid debts.",
                "actions": [
                  {
                    "caption": "Stand aside",
                    "executor": {
                      "Simple": {
                        "label": "The bed is taken. The peasant wails silently.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Stop him by force",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You toss him out. The sick peasant thanks you.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "He fights back. You bruise each other. The bed remains.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "His guards beat you down harshly.",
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
                "caption": "Rat Infestation",
                "description": "Rats chew at the weak in dark corners. Disease spreads quickly.",
                "actions": [
                  {
                    "caption": "Poison them",
                    "executor": {
                      "Simple": {
                        "label": "Rats die. The smell thickens. Patients cough more.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Chase them away",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You drive off the vermin swiftly.",
                          "consequences": [
                            "HealAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You get some bites, but reduce the rats.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "They swarm you fiercely. You retreat, bitten badly.",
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
                "caption": "Feverish Old Man",
                "description": "Delirious and raving, he hits anyone near with his stick.",
                "actions": [
                  {
                    "caption": "Restrain him",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You hold him carefully until he calms.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He hits your arm. You manage to pin him. Painful, but done.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He thrashes wildly and bites your hand.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore him",
                    "executor": {
                      "Simple": {
                        "label": "He continues flailing at ghosts. Not your problem.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Hidden Treasure Rumor",
                "description": "Someone whispers of gold buried under a bed here.",
                "actions": [
                  {
                    "caption": "Dig under the bed",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You find a small chest of coins!",
                          "consequences": [
                            "OnePotionToAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You only uncover trash. Dust makes you sneeze.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You break the bed and it collapses on you.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Laugh at the rumor",
                    "executor": {
                      "Simple": {
                        "label": "You ignore the gossips. Maybe you missed gold.",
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
                "caption": "Moaning Nurse",
                "description": "She works alone, exhausted by the endless groans of the ill.",
                "actions": [
                  {
                    "caption": "Give her a break",
                    "executor": {
                      "Simple": {
                        "label": "She rests. A small act of mercy.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Force her to keep working",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "She obeys while sobbing, but order remains.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "She shouts at you; patients mutter angrily.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "She sparks a revolt among the sick. You can't contain them.",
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
                "caption": "Stolen Soap",
                "description": "No soap left for washing. The stench worsens each hour.",
                "actions": [
                  {
                    "caption": "Search lockers",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You find hidden soap with a sneaky caretaker.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You only find empty boxes. Nothing helpful.",
                          "consequences": []
                        },
                        "failure": {
                          "label": "You trigger a foul water trap. Disgusting!",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore it",
                    "executor": {
                      "Simple": {
                        "label": "The smell grows strong. You endure it.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Mysterious Disease",
                "description": "They cough up black bile. Fear spreads among the weak.",
                "actions": [
                  {
                    "caption": "Tend them carefully",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You help them endure, and your stamina grows too.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "You save a few, but you feel queasy.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You catch early signs of plague. You cough blood.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Stay away",
                    "executor": {
                      "Simple": {
                        "label": "You keep your distance, letting them suffer alone.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Night Screams",
                "description": "At midnight, shrieks echo through the halls, fueling dread.",
                "actions": [
                  {
                    "caption": "Investigate the cause",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You learn it’s bad medicine. You fix it swiftly.",
                          "consequences": [
                            "HealAll"
                          ]
                        },
                        "partial_success": {
                          "label": "You only calm some. Others remain in terror.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "They panic at your presence and batter you in fear.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore the screaming",
                    "executor": {
                      "Simple": {
                        "label": "You plug your ears, letting them cry into the dark.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Haunted Ward",
                "description": "Whispers say ghosts roam an empty ward, draining strength from patients.",
                "actions": [
                  {
                    "caption": "Confront the spirits",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You dispel a strange presence and feel triumphant.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Shadows swirl around you with disturbing whispers.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "Dark visions claw at your mind. You flee in terror.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Stay out",
                    "executor": {
                      "Simple": {
                        "label": "You do not venture in. You reject silly ghost tales.",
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
            "units": 2,
            "events": [
              {
                "caption": "Thief Among the Sick",
                "description": "A sly man steals from sleeping patients.",
                "actions": [
                  {
                    "caption": "Catch him",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You seize him. Some goods are recovered.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He slips away but drops a few items.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He stabs you and vanishes into a corridor.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore him",
                    "executor": {
                      "Simple": {
                        "label": "Not your problem. You avoid trouble.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Angry Mother",
                "description": "She screams her child is not getting care. She blames you.",
                "actions": [
                  {
                    "caption": "Soothe her",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You calm her, and she thanks you tearfully.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "She half-believes you. You get a slap but no riot.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "She scratches your face, cursing your name.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Push her away",
                    "executor": {
                      "Simple": {
                        "label": "She falls back, sobbing angrily. You stay out of further trouble.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Overcrowded Hall",
                "description": "Patients pack the hallway, shouting for blankets and food.",
                "actions": [
                  {
                    "caption": "Organize them",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You restore order swiftly. Some are grateful.",
                          "consequences": [
                            "HealAll"
                          ]
                        },
                        "partial_success": {
                          "label": "They listen halfway, leaving you stressed.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "They riot, trampling you in panic.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Leave them in chaos",
                    "executor": {
                      "Simple": {
                        "label": "You sigh and step back, letting them fend for themselves.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Fallen Candles",
                "description": "Candles spill on the floor, threatening a fire.",
                "actions": [
                  {
                    "caption": "Put out the flame quickly",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You save the ward from a blaze.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Minor burns on your hand. Fire is contained just in time.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "Flames spread. You and others choke in the smoke.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Kick them aside",
                    "executor": {
                      "Simple": {
                        "label": "They roll away, smoking a bit, but no big harm done.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Moldy Bread",
                "description": "Only moldy loaves remain on a table for the hungry.",
                "actions": [
                  {
                    "caption": "Give it to patients",
                    "executor": {
                      "Simple": {
                        "label": "They eat or toss it aside. You remain safe.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Eat it yourself",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 12,
                            "partial_success": 6
                          }
                        },
                        "success": {
                          "label": "You endure the taste and feel slightly stronger.",
                          "consequences": [
                            "HealHero"
                          ]
                        },
                        "partial_success": {
                          "label": "Your stomach churns painfully.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "Severe cramps strike you. You collapse, drooling.",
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
      "name": "Council of Fools",
      "briefing": "You must speak to a council of greedy nobles who plan a worthless festival in a starving town. They want you to 'clean up' problems quietly.",
      "debriefing_success": "You have appeased these pompous fools. They toss you a few coins for your trouble.",
      "debriefing_failure": "You failed. The nobles scorn your weakness. They suggest you try again—if you want their dirty silver.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level2",
            "units": 2,
            "events": [
              {
                "caption": "Foul Feast",
                "description": "A table of rotting meat prepared for the council’s banquet.",
                "actions": [
                  {
                    "caption": "Hide the rotten smell",
                    "executor": {
                      "Simple": {
                        "label": "You toss some spices on it. The council might not notice.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Taste the meat to check safety",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "Your iron stomach endures. You ensure it is edible enough.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "You choke a bit. You feel queasy.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You vomit, humiliating yourself before bored nobles.",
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
                "caption": "Obnoxious Herald",
                "description": "He yells praises of the council, ignoring the hungry crowd.",
                "actions": [
                  {
                    "caption": "Stop his shouting politely",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "He sees reason and keeps quiet, saving everyone's ears.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He shouts less but sneers at you.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He mocks you, and onlookers laugh at your feeble attempt.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Walk away",
                    "executor": {
                      "Simple": {
                        "label": "You do nothing. His loud voice echoes behind you.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Enraged Farmer",
                "description": "He storms in, demanding grain from the council. Guards eye him menacingly.",
                "actions": [
                  {
                    "caption": "Side with farmer",
                    "executor": {
                      "Simple": {
                        "label": "You push guards aside. The farmer nods, but the nobles sneer.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Help guards restrain him",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You pin him down swiftly. Nobles applaud you like a dog.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He struggles. You both get bruised. Guards laugh at the scuffle.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He headbutts you. You stagger in shame.",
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
                "caption": "Wine Crisis",
                "description": "Barrels of expensive wine have gone sour. The council is furious.",
                "actions": [
                  {
                    "caption": "Pretend it tastes fine",
                    "executor": {
                      "Simple": {
                        "label": "You fake compliments. Nobles suspect nothing yet.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Try to purify it with knowledge",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You salvage the wine with herbs. Nobles cheer your skill.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You improve it slightly, but the aftertaste remains bitter.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "Your mix fails. The wine reeks worse than manure.",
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
                "caption": "Cackling Jester",
                "description": "The jester’s jokes about starving peasants amuse the council but anger you.",
                "actions": [
                  {
                    "caption": "Laugh along",
                    "executor": {
                      "Simple": {
                        "label": "You join the cruel jokes. Nobles grin, peasants sigh.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Scold him openly",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You dodge his barbs and silence his mockery.",
                          "consequences": [
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "He taunts you. You slip on a banana peel, causing laughter.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You become the butt of new jokes. The court laughs at your expense.",
                          "consequences": [
                            "MediumDamageToHero"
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
            "level": "Level2",
            "units": 4,
            "events": [
              {
                "caption": "Boiling Cauldron",
                "description": "An enormous pot of soup for the council overflows, scalding the floor.",
                "actions": [
                  {
                    "caption": "Turn off the heat",
                    "executor": {
                      "Simple": {
                        "label": "You quickly reduce the fire. Steam fills your nose.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Taste test the soup",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "Surprisingly good. You gain hardy resolve.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "It burns your tongue. You manage not to scream.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "Scalding liquid spills, burning you more severely.",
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
                "caption": "Noble’s Request",
                "description": "A rich lord commands you to polish his shoes in front of everyone.",
                "actions": [
                  {
                    "caption": "Obey grudgingly",
                    "executor": {
                      "Simple": {
                        "label": "He laughs at your servitude. You remain humble.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Refuse and stand tall",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "He steps back, alarmed by your bold strength.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He scoffs and calls the guards, but you hold your ground for a moment.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "Guards pin you down, forcing you to polish anyway.",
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
                "caption": "Frightened Maid",
                "description": "She drops a tray of bread, kneeling in terror at the noble’s anger.",
                "actions": [
                  {
                    "caption": "Help her up",
                    "executor": {
                      "Simple": {
                        "label": "She whispers thanks. The nobles roll their eyes.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Scold her for clumsiness",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "She realizes her mistake. She avoids further accidents.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "She sobs in confusion, dropping more crumbs. You feel awkward.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "She flees in tears, the crowd blaming you.",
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
                "caption": "Peasant Protesters",
                "description": "A group of ragged folk outside the hall, chanting for bread.",
                "actions": [
                  {
                    "caption": "Disperse them by threat",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "They run off, intimidated by your stance.",
                          "consequences": [
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "They throw insults, but scatter eventually.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "They swarm you, knocking you down in frustration.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Give them a few coins",
                    "executor": {
                      "Simple": {
                        "label": "They take your coins and quiet down, though the nobles frown.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Sour Deal",
                "description": "A noble wants you to sign a contract binding your future for little pay.",
                "actions": [
                  {
                    "caption": "Sign it",
                    "executor": {
                      "Simple": {
                        "label": "You accept terrible terms. He flashes a smug grin.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Refuse outright",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You stand firm. The noble swears but relents.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "He curses you, threatens you with half a payment.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He tears the parchment and has you thrown outside.",
                          "consequences": [
                            "MediumDamageToHero"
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
            "level": "Level2",
            "units": 2,
            "events": [
              {
                "caption": "Rampaging Hog",
                "description": "A furious boar escaped the council’s feast, charging anyone in sight.",
                "actions": [
                  {
                    "caption": "Wrestle it",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You subdue the creature, gaining respect from watchers.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "It injures your leg, but you hold on until it tires.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "It gores you painfully; you collapse in front of gasping nobles.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Let others handle it",
                    "executor": {
                      "Simple": {
                        "label": "Guards chase the hog around. You keep your distance.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Spoiled Daughter",
                "description": "A young lady demands you carry her across a muddy path, or she will complain to the council.",
                "actions": [
                  {
                    "caption": "Carry her",
                    "executor": {
                      "Simple": {
                        "label": "She laughs haughtily as you trudge in mud.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Refuse curtly",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "She stumbles alone, splashing her gown. You dodge her tantrum.",
                          "consequences": [
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "She shrieks as she falls. You get spattered too.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "Guards arrive and force you to comply, humiliating you.",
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
                "caption": "Secret Document",
                "description": "A parchment detailing the council’s corruption catches your eye on a desk.",
                "actions": [
                  {
                    "caption": "Steal it for evidence",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You pocket it quietly. Powerful leverage indeed.",
                          "consequences": [
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "A guard nearly spots you. You hide the paper quickly.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You knock over a candle. Guards rush in, grabbing you.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore it",
                    "executor": {
                      "Simple": {
                        "label": "You do not meddle in politics. You walk away.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Drunken Confrontation",
                "description": "A boozed-up noble challenges you to a duel for entertainment.",
                "actions": [
                  {
                    "caption": "Accept the duel",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "You trounce him. The crowd claps nervously.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You both exchange painful hits. The duel ends in a tie.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He stabs you unexpectedly. You fall in disgrace.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Refuse politely",
                    "executor": {
                      "Simple": {
                        "label": "He calls you a coward. You avoid bloodshed for now.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Angry Servants",
                "description": "Fed up with the council's abuse, they plan a small rebellion behind the kitchen.",
                "actions": [
                  {
                    "caption": "Encourage them",
                    "executor": {
                      "Simple": {
                        "label": "They grin, sharpen makeshift knives. A day of reckoning may come.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Warn the nobles",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 17,
                            "partial_success": 10
                          }
                        },
                        "success": {
                          "label": "Nobles reward you with a sly nod and a coin purse.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "They half-believe you. Possibly they'll watch the servants. You remain uneasy.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "They laugh at your warning. Later, the servants glare at you angrily.",
                          "consequences": [
                            "MediumDamageToAll"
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
      "name": "Feast of Arrogance",
      "briefing": "This time, a group of decadent nobles hosts a twisted party in the castle. You must keep order while their vicious amusements cause chaos.",
      "debriefing_success": "Despite the obscene display, you survived their demands. A few gold coins now rest in your pouch.",
      "debriefing_failure": "You let the party descend into madness. The guests blame you. Perhaps you try again later, if you can stomach it.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level2",
            "units": 2,
            "events": [
              {
                "caption": "Butcher Show",
                "description": "A butcher demonstrates 'entertainment' by carving large chunks of questionable meat.",
                "actions": [
                  {
                    "caption": "Assist calmly",
                    "executor": {
                      "Simple": {
                        "label": "You hold the dripping cuts while the crowd gawks.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Stop this horror",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You break his cleaver, halting the bloody show.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He wounds your arm but flees when you roar at him.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He laughs and slashes you. The nobles cheer his brutality.",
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
                "caption": "Fire Eater",
                "description": "A performer spits flames near piled kegs of ale.",
                "actions": [
                  {
                    "caption": "Warn him to keep distance",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "He takes your advice, and the crowd avoids a fiery explosion.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He half-listens; a small flare singes your clothes.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "He laughs and a barrel explodes, burning many.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Enjoy the show",
                    "executor": {
                      "Simple": {
                        "label": "You grin at the sparks. Danger grows, but you do nothing.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Downstairs Rioters",
                "description": "Servants downstairs are revolting for better pay. The baron wants it crushed at once.",
                "actions": [
                  {
                    "caption": "Talk them down peacefully",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "A few words calm them, preventing a bloodbath.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "Some calm, others remain furious. You take a few bruises.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "They brandish knives, forcing you to flee upstairs.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Attack them",
                    "executor": {
                      "Simple": {
                        "label": "You charge in with steel, scattering them at a cruel cost.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Musician’s Plea",
                "description": "A frightened violinist begs you to protect him, as the drunken guests demand he plays faster.",
                "actions": [
                  {
                    "caption": "Shield him from the drunks",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You handle the drunks easily. The musician is safe.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "A drunk smashes a bottle on you, but you still protect him.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "The drunks overwhelm you, forcing the violinist to play on dangerously.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore his plea",
                    "executor": {
                      "Simple": {
                        "label": "He scrambles alone, trying to meet the mad demands.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Golden Chair",
                "description": "A baroness demands you carry her big gold chair into the dance hall. It looks heavy.",
                "actions": [
                  {
                    "caption": "Lift it alone",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You carry the chair with a grin, impressing the guests.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "Your back screams, but you manage to drag it halfway.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You drop it. The baroness shrieks in rage.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Refuse and walk away",
                    "executor": {
                      "Simple": {
                        "label": "She hurls insults. You avoid her petty demands.",
                        "consequences": []
                      }
                    }
                  }
                ]
              }
            ]
          },
          {
            "level": "Level3",
            "units": 1,
            "events": [
              {
                "caption": "Poisoned Dishes",
                "description": "Some guests fell ill after tasting exotic sauces. Suspicions run wild.",
                "actions": [
                  {
                    "caption": "Test the sauce",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You handle the poison well, identifying it quickly.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "You feel dizzy but warn others in time.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You collapse, frothing at the mouth. Others panic.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Demand the chef fix this",
                    "executor": {
                      "Simple": {
                        "label": "He rushes to cleanse the dishes, trembling at the baron’s wrath.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Waltz of Fools",
                "description": "Fancy nobles dance wildly, ignoring shattered glass on the floor.",
                "actions": [
                  {
                    "caption": "Clear the broken glass",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You deftly remove the shards. Dancers remain safe.",
                          "consequences": [
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "Small cuts on your hand, but the floor is mostly clear.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You slip and slice your leg. Dancers laugh and swirl on.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Let them dance in danger",
                    "executor": {
                      "Simple": {
                        "label": "You watch from a corner as feet bleed. The mad ball continues.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Jeering Knight",
                "description": "A knight mocks your ‘peasant’ skill, slamming his goblet on the table.",
                "actions": [
                  {
                    "caption": "Challenge him to arm wrestling",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You overpower him, humbling his pride.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He nearly wins, but you endure. Both arms ache.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He slams your arm down, laughing in your face.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Dismiss his rudeness",
                    "executor": {
                      "Simple": {
                        "label": "You say nothing. He taunts you more, but you remain calm.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Corrupt Priest",
                "description": "He preaches about ‘charity’ while pocketing gold from drunk nobles.",
                "actions": [
                  {
                    "caption": "Expose his greed",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "He stutters as you reveal his pockets of coins. Some cheer your honesty.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He denies half your claims. You look a bit foolish.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He outtalks you with fancy words, making you seem ignorant.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Let him continue",
                    "executor": {
                      "Simple": {
                        "label": "He smiles as he robs the drunk. You stay out of it.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Miserable Entertainer",
                "description": "A performer collapses from exhaustion, but the guests demand more. They ask you to whip him into dancing again.",
                "actions": [
                  {
                    "caption": "Refuse to whip him",
                    "executor": {
                      "Simple": {
                        "label": "You stand aside, ignoring the jeers of the crowd.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Comply with cruelty",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "He leaps up and obeys, the crowd cheers your control.",
                          "consequences": [
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "He staggers to his feet. You feel a pang of guilt.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "He collapses for good, the crowd blaming you instead of themselves.",
                          "consequences": [
                            "MediumDamageToAll"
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
            "level": "Level2",
            "units": 2,
            "events": [
              {
                "caption": "Drunken Duke",
                "description": "He wobbles around, demanding more wine while brandishing a sword.",
                "actions": [
                  {
                    "caption": "Guide him away to rest",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "He collapses snoring. No more danger for now.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "He sways, mutters, and nicks your arm lightly.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "He lashes out in a drunken rage, hurting you.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Knock him out",
                    "executor": {
                      "Simple": {
                        "label": "A swift punch. He crumples. The watchers gasp, but no one stops you.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Broken Gate",
                "description": "An old gate near the hall has fallen, blocking passage.",
                "actions": [
                  {
                    "caption": "Lift it aside",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You heave it away. People continue their partying route.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "It scrapes your leg as you drag it. Painful but done.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "Gate crushes your foot. You yelp in agony.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Find another path",
                    "executor": {
                      "Simple": {
                        "label": "You avoid manual labor, letting others deal with the gate.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Guard’s Dilemma",
                "description": "A guard begs for your help as his superior bullies him for not shining armor properly.",
                "actions": [
                  {
                    "caption": "Stand up for the guard",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You stare down the bully. He backs off fearfully.",
                          "consequences": [
                            "BonusToHeroSTR"
                          ]
                        },
                        "partial_success": {
                          "label": "He shouts back. You trade insults, leaving you rattled.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "He flogs you with a whip. The guard thanks you weakly.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Ignore the problem",
                    "executor": {
                      "Simple": {
                        "label": "You do not interfere. The guard endures more abuse.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Shattered Mirror",
                "description": "A large mirror used for décor is broken on the floor, shards reflecting the torchlight eerily.",
                "actions": [
                  {
                    "caption": "Clean it up quickly",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You gather shards safely, avoiding deep cuts.",
                          "consequences": [
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "Small nicks on your fingers, but better than nothing.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You slice open your hand badly, leaving a bleeding trail.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Leave the shards",
                    "executor": {
                      "Simple": {
                        "label": "You let someone else deal with the mess. You keep your feet safe.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Noisy Revelers",
                "description": "Some rowdy guests block an important corridor, refusing to move.",
                "actions": [
                  {
                    "caption": "Force them aside",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 22,
                            "partial_success": 13
                          }
                        },
                        "success": {
                          "label": "You push them easily, clearing the path.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You strain to move them, hurting a shoulder.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "They shove you back, sending you sprawling.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Wait them out",
                    "executor": {
                      "Simple": {
                        "label": "You stand aside, letting them sing drunken songs.",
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
      "name": "Debt of the Dead",
      "briefing": "The baron has forced you on one final errand: collect taxes from haunted cemeteries and cursed ruins, where the living pay with their souls.",
      "debriefing_success": "You finish your grim work among graves. The baron smirks at his coins. You scrape by with your life—this time.",
      "debriefing_failure": "You failed. The dead took their toll, and the baron has no pity. You can try later if you still breathe.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level3",
            "units": 2,
            "events": [
              {
                "caption": "Wailing Spirits",
                "description": "Ghostly moans echo around crumbling tombstones. They crave the warmth of the living.",
                "actions": [
                  {
                    "caption": "Offer them a coin",
                    "executor": {
                      "Simple": {
                        "label": "You toss a coin onto a grave. Silence falls for a moment.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Challenge them with holy verse",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "The ghosts vanish, soothed by your words.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "They fade slightly, but some wail in your mind.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "They swirl around, draining your warmth.",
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
                "caption": "Rotting Crypt",
                "description": "The door crumbles, revealing stench and gloom. Something inside slithers.",
                "actions": [
                  {
                    "caption": "Enter bravely",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You cut down a lurking horror, winning grim treasure.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You fend it off but suffer nasty scratches.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "A slimy creature mauls your flesh. You flee half-dead.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Seal it shut again",
                    "executor": {
                      "Simple": {
                        "label": "You pile rubble to close the entrance, ignoring foul growls.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Taxing the Undead",
                "description": "You find skeletons wandering aimlessly, clutching old coins. The baron wants those coins…",
                "actions": [
                  {
                    "caption": "Try to collect them peacefully",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "Your words confuse the skeletons, and they hand over coins.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "They drop a few coins but rattle threateningly.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "They attack, clacking bones on your armor.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Smash them first",
                    "executor": {
                      "Simple": {
                        "label": "They crumble to dust. You collect scattered coins for the baron.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Ghastly Moat",
                "description": "A foul moat circles the ruin, thick with eerie slime and cursed water.",
                "actions": [
                  {
                    "caption": "Swim across",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You dodge lurking shapes. You reach safety drenched in gloom.",
                          "consequences": [
                            "BonusToHeroAGL"
                          ]
                        },
                        "partial_success": {
                          "label": "Something brushes your leg, leaving chills.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "A spectral hand pulls you under, nearly drowning you.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Toss planks to cross",
                    "executor": {
                      "Simple": {
                        "label": "A makeshift bridge. You avoid the water’s grasp.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Binding Ritual",
                "description": "A mad cultist tries to enslave the dead souls to serve the baron’s demands.",
                "actions": [
                  {
                    "caption": "Stop the ritual",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You break the circle, freeing tormented souls.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "The circle falters, you get ghostly burns on your arms.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "The cultist curses you, and shadows claw your body.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Let him finish",
                    "executor": {
                      "Simple": {
                        "label": "Souls howl in agony, but the baron gains more undead servants. You stand aside.",
                        "consequences": []
                      }
                    }
                  }
                ]
              }
            ]
          },
          {
            "level": "Level3",
            "units": 4,
            "events": [
              {
                "caption": "Shrine of Bones",
                "description": "Piles of bones form a grotesque altar. An ominous glow pulses within.",
                "actions": [
                  {
                    "caption": "Investigate the glow",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You discover hidden runes. You siphon faint arcane power.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "The runes flicker, giving you a splitting headache.",
                          "consequences": [
                            "TraumaToHeroINT"
                          ]
                        },
                        "failure": {
                          "label": "The altar blasts you with foul energy.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Smash it",
                    "executor": {
                      "Simple": {
                        "label": "Bones scatter with a crash. The glow fades. You move on.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Dead Baron’s Tomb",
                "description": "A forgotten baron’s coffin stands open. His eyes glow with unholy light.",
                "actions": [
                  {
                    "caption": "Bow respectfully",
                    "executor": {
                      "Simple": {
                        "label": "You show false respect to avoid angering his spirit.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Fight the undead baron",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You crush his bones. Dust settles in the coffin.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "He claws your chest, but you finally break his skull.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "He hurls you into a wall. Your ribs scream in agony.",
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
                "caption": "Soul Tax Collector",
                "description": "A twisted specter tries to extract taxes not from gold, but from your life force.",
                "actions": [
                  {
                    "caption": "Resist with willpower",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You endure its draining shriek, forcing it to retreat.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "It steals a bit of your energy, but you still stand.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You collapse, weakened as it feasts on your spirit.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Offer it a token",
                    "executor": {
                      "Simple": {
                        "label": "You drop a charm on the floor. The specter hesitates before leaving.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Coffin Crawlers",
                "description": "Dozens of pale limbs drag themselves from broken coffins, aimlessly seeking life.",
                "actions": [
                  {
                    "caption": "Burn them",
                    "executor": {
                      "Simple": {
                        "label": "Flames devour the writhing bodies, a gruesome sight.",
                        "consequences": []
                      }
                    }
                  },
                  {
                    "caption": "Hack them apart",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You chop them swiftly, reducing them to twitching scraps.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "They scratch your legs before you repel them.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "They overwhelm you in a flurry of cold hands.",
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
                "caption": "Cursed Well",
                "description": "The water below glows sickly green. A whisper invites you to drink for ‘eternal vigor.’",
                "actions": [
                  {
                    "caption": "Drink it",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "Miraculously, you feel rejuvenated, if a bit uneasy.",
                          "consequences": [
                            "HealHero"
                          ]
                        },
                        "partial_success": {
                          "label": "A foul taste leaves you dizzy. Some effect helps, but at a cost.",
                          "consequences": [
                            "SmallDamageToHero",
                            "BonusToHeroLCK"
                          ]
                        },
                        "failure": {
                          "label": "You retch violently, your body rejecting the cursed liquid.",
                          "consequences": [
                            "CriticalDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Refuse the whisper",
                    "executor": {
                      "Simple": {
                        "label": "You do not trust green water. You back away from the well.",
                        "consequences": []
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
                "caption": "Haunted Gateway",
                "description": "At last, an ancient arch leading to a deeper crypt. Swirling mist flows around it.",
                "actions": [
                  {
                    "caption": "Enter the gateway",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "sta": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You pass through, your strength unwavering.",
                          "consequences": [
                            "BonusToHeroSTA"
                          ]
                        },
                        "partial_success": {
                          "label": "The mist saps your vigor, but you stagger onward.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "You collapse in the swirling fog, choking on dread.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Destroy the arch",
                    "executor": {
                      "Simple": {
                        "label": "You topple the stones, blocking the path. The mist dissipates.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Whispering Skulls",
                "description": "Rows of skulls embedded in a wall mutter secrets of the dead.",
                "actions": [
                  {
                    "caption": "Listen for knowledge",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "int": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "Their words teach you grim arcana.",
                          "consequences": [
                            "BonusToHeroINT"
                          ]
                        },
                        "partial_success": {
                          "label": "You glean scattered clues while your head pounds.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "Their endless whispers drive you mad for a moment.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Silence them with force",
                    "executor": {
                      "Simple": {
                        "label": "Your strikes break a few skulls. The rest keep chattering softly.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Bound Shade",
                "description": "A spirit locked to a pillar, forced to guard the final crypt for centuries.",
                "actions": [
                  {
                    "caption": "Free the shade",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "lck": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "Grateful, it blesses you with fleeting luck before fading away.",
                          "consequences": [
                            "BonusToHeroLCK"
                          ]
                        },
                        "partial_success": {
                          "label": "It half-breaks its bonds, screaming in pain. A surge hits you.",
                          "consequences": [
                            "SmallDamageToAll"
                          ]
                        },
                        "failure": {
                          "label": "Chains of spectral force lash out, wounding you deeply.",
                          "consequences": [
                            "MediumDamageToAll"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Leave it chained",
                    "executor": {
                      "Simple": {
                        "label": "You spare no time for pity. The shade’s eyes follow you silently.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Bone Mosaic",
                "description": "The walls form a macabre pattern of mortal remains. Some pieces shift as if alive.",
                "actions": [
                  {
                    "caption": "Examine the mosaic",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "agl": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "You dodge moving bones and find a hidden relic.",
                          "consequences": [
                            "OnePotionToHero"
                          ]
                        },
                        "partial_success": {
                          "label": "A bony hand scratches your arm as you grab the relic.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "The mosaic collapses on you, burying you briefly.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Break it apart",
                    "executor": {
                      "Simple": {
                        "label": "You shatter the display into dusty fragments.",
                        "consequences": []
                      }
                    }
                  }
                ]
              },
              {
                "caption": "Door of Torment",
                "description": "A final iron door stands in your way, muffled screams echoing beyond.",
                "actions": [
                  {
                    "caption": "Open it",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": {
                            "success": 27,
                            "partial_success": 16
                          }
                        },
                        "success": {
                          "label": "Your might forces it open. You face the final horrors bravely.",
                          "consequences": [
                            "LvlUpHero"
                          ]
                        },
                        "partial_success": {
                          "label": "You strain your muscles. The door creaks open slowly, injuring your arms.",
                          "consequences": [
                            "SmallDamageToHero"
                          ]
                        },
                        "failure": {
                          "label": "The door resists. You slam into it and fall back wounded.",
                          "consequences": [
                            "MediumDamageToHero"
                          ]
                        }
                      }
                    }
                  },
                  {
                    "caption": "Retreat instead",
                    "executor": {
                      "Simple": {
                        "label": "You abandon the door, uncertain of the screams beyond.",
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
    }
  ]
}
"#;