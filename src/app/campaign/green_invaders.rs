pub const GREEN_INVADERS: &str = r#"
{
  "name": "Green Invaders",
  "description": "The land of Eldoria is under siege. A relentless horde of goblins, orcs, and dark knights have stormed across the borders, pillaging villages and spreading chaos. As the commander of the Allied Defense Forces, you must reclaim lost territory, protect civilians, and put an end to this invasion before it engulfs the kingdom.\nYour strategy and tactical decisions will determine the fate of Eldoria. Stand firm, rally your forces, and drive back the green-skinned menace!",
  "ending": "With Malgrin’s defeat, the Green Invaders have been scattered, and the kingdom is safe once more. The people of Eldoria rejoice, singing songs of your bravery and leadership. But war is never truly over—new threats will rise, and the kingdom will look to its defenders again. For now, enjoy the peace you have won, Commander.",
  "missions": [
    {
      "name": "First Contact",
      "briefing": "Commander, we have reports of goblin scouts raiding border villages. This is a clear prelude to a larger invasion. Your mission is to intercept the goblin raiders, eliminate their forward outposts, and secure the region before they establish a foothold. Expect light resistance, but stay vigilant. Where there are goblins, more threats may follow.",
      "debriefing_success": "Excellent work, Commander! The goblins have been routed, and their foothold has been eliminated. With this region secured, we can begin fortifying our defenses. But this was only the beginning—expect stronger forces ahead.",
      "debriefing_failure": "The goblins have overrun our forces, and their outposts remain intact. This failure puts the kingdom at greater risk. You must regroup and launch another attack to reclaim the region. Try again when you are ready.",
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
                "caption": "Goblin Ambush",
                "description": "Your scouts report goblins hiding in the trees, waiting for the perfect moment to strike.",
                "actions": [
                  {
                    "caption": "Charge into the ambush!",
                    "executor": {
                      "Simple": [
                        "Heroes take damage, but goblins are eliminated.",
                        [
                          {
                            "DamageToAll": 5
                          }
                        ]
                      ]
                    }
                  },
                  {
                    "caption": "Flank around and attack first.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 6,
                            "partial_success": 2
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": [
                          "Enemies defeated before they react.",
                          [
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Some goblins escape and hit the hero",
                          [
                            {
                              "BonusToHeroAttribute": [
                                "AGL",
                                1
                              ]
                            },
                            {
                              "DamageToHero": 5
                            }
                          ]
                        ],
                        "failure": [
                          "Goblins spot you and counterattack.",
                          [
                            {
                              "DamageToAll": 10
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Send a single hero as bait.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 5,
                            "partial_success": 2
                          }
                        },
                        "success": [
                          "Ambush neutralized with no harm.",
                          [
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Goblins notice the trick late.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToAll": 5
                            }
                          ]
                        ],
                        "failure": [
                          "Hero caught off guard.",
                          [
                            {
                              "DamageToHero": 20
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Retreat and avoid confrontation.",
                    "executor": {
                      "Simple": [
                        "Leave it behind. No risk, but no reward.",
                        []
                      ]
                    }
                  }
                ]
              },
              {
                "caption": "Trapped Supply Wagon",
                "description": "A supply wagon with valuable resources is stuck in a ravine.",
                "actions": [
                  {
                    "caption": "Try to push the wagon free.",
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
                        "success": [
                          "Supplies retrieved.",
                          [
                            {
                              "PotionsToHero": 2
                            },
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Some supplies lost.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToAll": 5
                            }
                          ]
                        ],
                        "failure": [
                          "The wagon breaks apart.",
                          [
                            {
                              "DamageToHeroAttribute": [
                                "STA",
                                2
                              ]
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Use magic to lift the wagon.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 6,
                            "partial_success": 2
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": [
                          "Supplies secured effortlessly.",
                          [
                            {
                              "BonusToHeroAttribute": [
                                "INT",
                                1
                              ]
                            },
                            {
                              "PotionsToAll": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Magic backfires.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToHeroAttribute": [
                                "INT",
                                1
                              ]
                            }
                          ]
                        ],
                        "failure": [
                          "Wagon collapses",
                          [
                            {
                              "DamageToHeroAttribute": [
                                "STA",
                                2
                              ]
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try to push the wagon free.",
                    "executor": {
                      "Simple": [
                        "Leave it behind. No risk, but no reward.",
                        []
                      ]
                    }
                  }
                ]
              }
            ]
          },
          {
            "level": "Level1",
            "units": 5,
            "events": [
              {
                "caption": "Goblin Ambush",
                "description": "Your scouts report goblins hiding in the trees, waiting for the perfect moment to strike.",
                "actions": [
                  {
                    "caption": "Charge into the ambush!",
                    "executor": {
                      "Simple": [
                        "Heroes take damage, but goblins are eliminated.",
                        [
                          {
                            "DamageToAll": 5
                          }
                        ]
                      ]
                    }
                  },
                  {
                    "caption": "Flank around and attack first.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 6,
                            "partial_success": 2
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": [
                          "Enemies defeated before they react.",
                          [
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Some goblins escape and hit the hero",
                          [
                            {
                              "BonusToHeroAttribute": [
                                "AGL",
                                1
                              ]
                            },
                            {
                              "DamageToHero": 5
                            }
                          ]
                        ],
                        "failure": [
                          "Goblins spot you and counterattack.",
                          [
                            {
                              "DamageToAll": 10
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Send a single hero as bait.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 5,
                            "partial_success": 2
                          }
                        },
                        "success": [
                          "Ambush neutralized with no harm.",
                          [
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Goblins notice the trick late.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToAll": 5
                            }
                          ]
                        ],
                        "failure": [
                          "Hero caught off guard.",
                          [
                            {
                              "DamageToHero": 20
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Retreat and avoid confrontation.",
                    "executor": {
                      "Simple": [
                        "Leave it behind. No risk, but no reward.",
                        []
                      ]
                    }
                  }
                ]
              },
              {
                "caption": "Trapped Supply Wagon",
                "description": "A supply wagon with valuable resources is stuck in a ravine.",
                "actions": [
                  {
                    "caption": "Try to push the wagon free.",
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
                        "success": [
                          "Supplies retrieved.",
                          [
                            {
                              "PotionsToHero": 2
                            },
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Some supplies lost.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToAll": 5
                            }
                          ]
                        ],
                        "failure": [
                          "The wagon breaks apart.",
                          [
                            {
                              "DamageToHeroAttribute": [
                                "STA",
                                2
                              ]
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Use magic to lift the wagon.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 6,
                            "partial_success": 2
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": [
                          "Supplies secured effortlessly.",
                          [
                            {
                              "BonusToHeroAttribute": [
                                "INT",
                                1
                              ]
                            },
                            {
                              "PotionsToAll": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Magic backfires.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToHeroAttribute": [
                                "INT",
                                1
                              ]
                            }
                          ]
                        ],
                        "failure": [
                          "Wagon collapses",
                          [
                            {
                              "DamageToHeroAttribute": [
                                "STA",
                                2
                              ]
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try to push the wagon free.",
                    "executor": {
                      "Simple": [
                        "Leave it behind. No risk, but no reward.",
                        []
                      ]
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
                "caption": "Goblin Ambush",
                "description": "Your scouts report goblins hiding in the trees, waiting for the perfect moment to strike.",
                "actions": [
                  {
                    "caption": "Charge into the ambush!",
                    "executor": {
                      "Simple": [
                        "Heroes take damage, but goblins are eliminated.",
                        [
                          {
                            "DamageToAll": 5
                          }
                        ]
                      ]
                    }
                  },
                  {
                    "caption": "Flank around and attack first.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": {
                            "success": 6,
                            "partial_success": 2
                          },
                          "int": null,
                          "sta": null,
                          "lck": null
                        },
                        "success": [
                          "Enemies defeated before they react.",
                          [
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Some goblins escape and hit the hero",
                          [
                            {
                              "BonusToHeroAttribute": [
                                "AGL",
                                1
                              ]
                            },
                            {
                              "DamageToHero": 5
                            }
                          ]
                        ],
                        "failure": [
                          "Goblins spot you and counterattack.",
                          [
                            {
                              "DamageToAll": 10
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Send a single hero as bait.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": null,
                          "sta": null,
                          "lck": {
                            "success": 5,
                            "partial_success": 2
                          }
                        },
                        "success": [
                          "Ambush neutralized with no harm.",
                          [
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Goblins notice the trick late.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToAll": 5
                            }
                          ]
                        ],
                        "failure": [
                          "Hero caught off guard.",
                          [
                            {
                              "DamageToHero": 20
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Retreat and avoid confrontation.",
                    "executor": {
                      "Simple": [
                        "Leave it behind. No risk, but no reward.",
                        []
                      ]
                    }
                  }
                ]
              },
              {
                "caption": "Trapped Supply Wagon",
                "description": "A supply wagon with valuable resources is stuck in a ravine.",
                "actions": [
                  {
                    "caption": "Try to push the wagon free.",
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
                        "success": [
                          "Supplies retrieved.",
                          [
                            {
                              "PotionsToHero": 2
                            },
                            {
                              "LvlUpToHero": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Some supplies lost.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToAll": 5
                            }
                          ]
                        ],
                        "failure": [
                          "The wagon breaks apart.",
                          [
                            {
                              "DamageToHeroAttribute": [
                                "STA",
                                2
                              ]
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Use magic to lift the wagon.",
                    "executor": {
                      "AttributeCheck": {
                        "requirements": {
                          "str": null,
                          "agl": null,
                          "int": {
                            "success": 6,
                            "partial_success": 2
                          },
                          "sta": null,
                          "lck": null
                        },
                        "success": [
                          "Supplies secured effortlessly.",
                          [
                            {
                              "BonusToHeroAttribute": [
                                "INT",
                                1
                              ]
                            },
                            {
                              "PotionsToAll": 1
                            }
                          ]
                        ],
                        "partial_success": [
                          "Magic backfires.",
                          [
                            {
                              "PotionsToHero": 1
                            },
                            {
                              "DamageToHeroAttribute": [
                                "INT",
                                1
                              ]
                            }
                          ]
                        ],
                        "failure": [
                          "Wagon collapses",
                          [
                            {
                              "DamageToHeroAttribute": [
                                "STA",
                                2
                              ]
                            }
                          ]
                        ]
                      }
                    }
                  },
                  {
                    "caption": "Try to push the wagon free.",
                    "executor": {
                      "Simple": [
                        "Leave it behind. No risk, but no reward.",
                        []
                      ]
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
      "name": "Orcish Onslaught",
      "briefing": "The goblins were merely the vanguard. Our scouts report a massive orc warband marching towards the city of Dawnkeep. If they breach its defenses, thousands will perish. We must intercept the orcs before they reach the city and break their advance. Expect heavily armored warriors and brutal melee combat. Utilize defenses and ranged attacks to weaken their assault.",
      "debriefing_success": "Victory is ours! The orcs have been crushed, and Dawnkeep remains safe. The enemy is regrouping, but we have bought precious time to reinforce our positions. Prepare for the final battle ahead.",
      "debriefing_failure": "Dawnkeep has fallen. The orcs have razed the city, and many lives have been lost. This failure cannot stand! We must gather our forces and try again before the enemy tightens their grip. Prepare to launch a counteroffensive.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level1",
            "units": 6,
            "events": []
          },
          {
            "level": "Level2",
            "units": 4,
            "events": []
          },
          {
            "level": "Level2",
            "units": 3,
            "events": []
          },
          {
            "level": "Level1",
            "units": 5,
            "events": []
          }
        ]
      }
    },
    {
      "name": "The Black Blade",
      "briefing": "The mastermind behind this invasion has revealed himself—a Dark Knight known as Lord Malgrin. He commands the remnants of the goblin and orc forces, and he has fortified his stronghold deep within the Blackstone Mountains. This is our final chance to end the invasion. You must infiltrate the stronghold, defeat Malgrin, and shatter the enemy’s leadership once and for all.",
      "debriefing_success": "Malgrin is dead, and the enemy army is in full retreat! With their leader vanquished, the invasion collapses. You have saved Eldoria and restored peace to the land. The kingdom will forever honor your name.",
      "debriefing_failure": "Our forces have been repelled, and Malgrin still stands. We cannot let his reign of terror continue. Regroup your army, rethink your strategy, and strike again when you are ready. The fate of Eldoria rests in your hands.",
      "spec": {
        "zones": [
          {
            "level": "Home",
            "units": 0,
            "events": []
          },
          {
            "level": "Level1",
            "units": 8,
            "events": []
          },
          {
            "level": "Level2",
            "units": 7,
            "events": []
          },
          {
            "level": "Level3",
            "units": 1,
            "events": []
          },
          {
            "level": "Level2",
            "units": 6,
            "events": []
          },
          {
            "level": "Level1",
            "units": 10,
            "events": []
          }
        ]
      }
    }
  ]
}
"#;
