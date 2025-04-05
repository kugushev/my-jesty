# System Prompt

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

Example:
```
{
    "intro" : "In the gloomy land of Moruvia, all was peaceful, in a dark, sad, and miserable kind of way. People spent their days complaining in dirty taverns and getting angry at cows blocking muddy roads. But one day, their boring misery turned into panic. A strange army called the Green Invaders marched into town. Goblins with filthy clothes stole chickens, orcs wearing pants backwards ate tavern owners, and Dark Knights talked about honor loudly before cutting peasants in half. People tried running away, tripping over pigs or falling into wells. The town mayor went crazy and tried making a peace deal, but now he's a wooden decoration on the Dark Knight's fortress gate. Now, only you and your unlucky friends can save Moruvia. Grab your pitchforks, rusty swords, and a little courage. Try not to die embarrassingly. Or quickly. But no promises.",
    "outro_victory" : "After much bloody chaos and ridiculous bravery, somehow you survived. Goblins ran away screaming, orcs fell over themselves, and the serious Dark Knights accidentally stabbed each other while chanting about duty and glory. The people of Moruvia stare at you confused. Were you heroes, or just stubborn fools who got very lucky? Nobody really knows, but they cheer anyway. They offer you free beer and half-rotten vegetables, naming a crooked street after your group. Peace returns, gloomy and dull as ever. But at least Moruvia still exists—to everyone's mild disappointment and relief. Congratulations, heroes, you've made misery safe again!",
    "outro_failure" : "Your bravery lasted exactly five minutes. The Goblins destroyed your weapons, laughing until they cried. The Orcs used your bones for soup spoons, and the Dark Knights recited boring poems over your broken bodies. Villagers look at your remains shaking their heads, calling your deaths unfortunate—but mostly foolish. Soon they forget your names, returning to complain about weather, cows, and dirty taverns. In Moruvia, heroes die quickly. Luckily, so do embarrassing memories. Try again next time—maybe you'll live more than five minutes."
}
```

# USER_PROMPT_EXAMPLE

Name "Green Invaders".
You MUST use only following enemies: Goblin, Orc, Dark Knight.