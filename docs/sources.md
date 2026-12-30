# Sources for the battle tests

This index contains 1668 links to 1258 pages or files.
Each link appears once. Two sections of the same page can have different links.
The second column links to the rule or result that uses the source.

Check the Polished Crystal rules first. Use the Japanese Pokémon Wiki for the applicable generation.
Use the cartridge results only for the games and conditions that the entries specify.
PolishedDex describes the same game. The code shows what the game does.
Pokémon Showdown and `@pkmn/sim` use the same simulator.
Issue reports identify previous observations. They do not establish a rule.

Use `cargo coverage --write` to update the index.

- [Bulbapedia](#bulbapedia) (273)
- [Cartridge tests](#cartridge-tests) (52)
- [Game code and revisions](#game-code-and-revisions) (322)
- [Issues and proposed changes](#issues-and-proposed-changes) (3)
- [Japanese Pokémon Wiki](#japanese-pokémon-wiki) (728)
- [Other references](#other-references) (56)
- [Pokémon Database](#pokémon-database) (102)
- [Pokémon Showdown and the simulator](#pokémon-showdown-and-the-simulator) (25)
- [Polished Crystal documentation](#polished-crystal-documentation) (53)
- [PolishedDex](#polisheddex) (49)
- [Smogon](#smogon) (5)

## Bulbapedia

| Source | Test or rule |
| --- | --- |
| [Accuracy](https://bulbapedia.bulbagarden.net/wiki/Accuracy) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Adaptability (Ability)](https://bulbapedia.bulbagarden.net/wiki/Adaptability_(Ability)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Affection](https://bulbapedia.bulbagarden.net/wiki/Affection) | [Game options](mechanics.md#game-options) |
| [Aftermath (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Aftermath_(Ability)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Magic Guard against Aftermath](regressions.md#magic-guard-against-aftermath) |
| [Air Balloon](https://bulbapedia.bulbagarden.net/wiki/Air_Balloon) | [Effects after substitute damage](regressions.md#effects-after-substitute-damage), [More than one hit](mechanics.md#more-than-one-hit) |
| [Armor Tail (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Armor_Tail_(Ability)#Effect) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [Assault Vest](https://bulbapedia.bulbagarden.net/wiki/Assault_Vest) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Attract (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Attract_(move)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Bad Dreams (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Bad_Dreams_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Baton Pass (move)](https://bulbapedia.bulbagarden.net/wiki/Baton_Pass_(move)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Baton Pass (move)#Effects not passed](https://bulbapedia.bulbagarden.net/wiki/Baton_Pass_(move)#Effects_not_passed) | [Replacement effects](mechanics.md#replacement-effects) |
| [Baton Pass (move)#Effects passed](https://bulbapedia.bulbagarden.net/wiki/Baton_Pass_(move)#Effects_passed) | [Replacement effects](mechanics.md#replacement-effects) |
| [Battle Tower (Generation II)](https://bulbapedia.bulbagarden.net/wiki/Battle_Tower_(Generation_II)) | [Battle Tower](mechanics.md#battle-tower) |
| [Belly Drum (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Belly_Drum_(move)#Effect) | [Belly Drum with Contrary](regressions.md#belly-drum-with-contrary), [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Berserk (Ability)](https://bulbapedia.bulbagarden.net/wiki/Berserk_(Ability)) | [Berserk after the last hit](regressions.md#berserk-after-the-last-hit) |
| [Big Root#Effect](https://bulbapedia.bulbagarden.net/wiki/Big_Root#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Leech Seed](regressions.md#leech-seed) |
| [Black Sludge](https://bulbapedia.bulbagarden.net/wiki/Black_Sludge) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Black Sludge#Effect](https://bulbapedia.bulbagarden.net/wiki/Black_Sludge#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Blizzard (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Blizzard_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Brave Bird (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Brave_Bird_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Brick Break (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Brick_Break_(move)#Effect) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Bright Powder#Effect](https://bulbapedia.bulbagarden.net/wiki/Bright_Powder#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Bug Bite (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Bug_Bite_(move)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Bug Bite against a substitute](regressions.md#bug-bite-against-a-substitute) |
| [Bug-Catching Contest](https://bulbapedia.bulbagarden.net/wiki/Bug-Catching_Contest) | [Special wild battles](mechanics.md#special-wild-battles) |
| [Bulbapedia](https://bulbapedia.bulbagarden.net/) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [Burn (status condition)](https://bulbapedia.bulbagarden.net/wiki/Burn_(status_condition)) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Catch rate#Critical capture](https://bulbapedia.bulbagarden.net/wiki/Catch_rate#Critical_capture) | [Capture rates](mechanics.md#capture-rates) |
| [Caught Pok%C3%A9mon](https://bulbapedia.bulbagarden.net/wiki/Caught_Pok%C3%A9mon) | [Capture rates](mechanics.md#capture-rates) |
| [Chesto Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Chesto_Berry#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Cloud Nine (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Cloud_Nine_(Ability)#Effect) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Confusion (status condition)](https://bulbapedia.bulbagarden.net/wiki/Confusion_(status_condition)) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Confusion (status condition)#Effect](https://bulbapedia.bulbagarden.net/wiki/Confusion_(status_condition)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Contact](https://bulbapedia.bulbagarden.net/wiki/Contact) | [Effects after substitute damage](regressions.md#effects-after-substitute-damage), [More than one hit](mechanics.md#more-than-one-hit), [Status and action order](mechanics.md#status-and-action-order) |
| [Contrary (Ability)](https://bulbapedia.bulbagarden.net/wiki/Contrary_(Ability)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Contrary (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Contrary_(Ability)#Effect) | [Belly Drum with Contrary](regressions.md#belly-drum-with-contrary) |
| [Counter (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Counter_(move)#Effect) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat) |
| [Covert Cloak#Effect](https://bulbapedia.bulbagarden.net/wiki/Covert_Cloak#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Critical hit](https://bulbapedia.bulbagarden.net/wiki/Critical_hit) | [Move power and damage](mechanics.md#move-power-and-damage), [Moves and turns](mechanics.md#moves-and-turns) |
| [Critical hit#Probability](https://bulbapedia.bulbagarden.net/wiki/Critical_hit#Probability) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Cud Chew (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Cud_Chew_(Ability)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Cud Chew with Leppa Berry](regressions.md#cud-chew-with-leppa-berry), [Cud Chew](regressions.md#cud-chew) |
| [Curse (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Curse_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Curse (move)#Generation V](https://bulbapedia.bulbagarden.net/wiki/Curse_(move)#Generation_V) | [Ghost Curse against a substitute](regressions.md#ghost-curse-against-a-substitute) |
| [Cursed Body (Ability)](https://bulbapedia.bulbagarden.net/wiki/Cursed_Body_(Ability)) | [Ability controls](mechanics.md#ability-controls) |
| [Custap Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Custap_Berry#Effect) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [Damage](https://bulbapedia.bulbagarden.net/wiki/Damage) | [Move power and damage](mechanics.md#move-power-and-damage), [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Damp Rock](https://bulbapedia.bulbagarden.net/wiki/Damp_Rock) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Defense Curl (move)](https://bulbapedia.bulbagarden.net/wiki/Defense_Curl_(move)) | [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Destiny Bond (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Destiny_Bond_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Destiny Knot#Effect](https://bulbapedia.bulbagarden.net/wiki/Destiny_Knot#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Dig (move)](https://bulbapedia.bulbagarden.net/wiki/Dig_(move)) | [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Dig (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Dig_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion), [Weather in battle](mechanics.md#weather-in-battle) |
| [Disable (move)](https://bulbapedia.bulbagarden.net/wiki/Disable_(move)) | [Move selection and PP](mechanics.md#move-selection-and-pp), [Replacement effects](mechanics.md#replacement-effects) |
| [Dragon Claw (move)](https://bulbapedia.bulbagarden.net/wiki/Dragon_Claw_(move)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Dream Eater (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Dream_Eater_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Drizzle (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Drizzle_(Ability)#Effect) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Early Bird (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Early_Bird_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Effort values](https://bulbapedia.bulbagarden.net/wiki/Effort_values) | [Experience and new moves](mechanics.md#experience-and-new-moves) |
| [Eject Button#Effect](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect) | [Eject Button after a switch move](regressions.md#eject-button-after-a-switch-move), [Replacement effects](mechanics.md#replacement-effects), [Suction Cups and the Eject Button](regressions.md#suction-cups-and-the-eject-button) |
| [Eject Pack](https://bulbapedia.bulbagarden.net/wiki/Eject_Pack) | [Replacement effects](mechanics.md#replacement-effects) |
| [Ember (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Ember_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Encore (move)](https://bulbapedia.bulbagarden.net/wiki/Encore_(move)) | [Move selection and PP](mechanics.md#move-selection-and-pp), [Replacement effects](mechanics.md#replacement-effects) |
| [Encore (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Encore_(move)#Effect) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [Endure (move)](https://bulbapedia.bulbagarden.net/wiki/Endure_(move)) | [More than one hit](mechanics.md#more-than-one-hit), [Protection and survival](mechanics.md#protection-and-survival) |
| [Enigma Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Enigma_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Enigma Berry at zero HP](regressions.md#enigma-berry-at-zero-hp) |
| [Escape](https://bulbapedia.bulbagarden.net/wiki/Escape) | [Battle results](mechanics.md#battle-results), [Items and field conditions](mechanics.md#items-and-field-conditions), [Special wild battles](mechanics.md#special-wild-battles) |
| [Escape prevention](https://bulbapedia.bulbagarden.net/wiki/Escape_prevention) | [Replacement effects](mechanics.md#replacement-effects) |
| [Experience](https://bulbapedia.bulbagarden.net/wiki/Experience) | [Experience and new moves](mechanics.md#experience-and-new-moves) |
| [Explosion (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Explosion_(move)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Explosion after Unnerve ends](regressions.md#explosion-after-unnerve-ends), [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Fainting](https://bulbapedia.bulbagarden.net/wiki/Fainting) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Farfetch%27d (Pok%C3%A9mon)#Evolution](https://bulbapedia.bulbagarden.net/wiki/Farfetch%27d_%28Pok%C3%A9mon%29#Evolution) | [Critical hits and evolution](mechanics.md#critical-hits-and-evolution) |
| [Figy Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Figy_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Flame Orb#Effect](https://bulbapedia.bulbagarden.net/wiki/Flame_Orb#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Flinch#Effect](https://bulbapedia.bulbagarden.net/wiki/Flinch#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Flinch#Generation II](https://bulbapedia.bulbagarden.net/wiki/Flinch#Generation_II) | [Status and action order](mechanics.md#status-and-action-order) |
| [Fly (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Fly_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Focus Band#Effect](https://bulbapedia.bulbagarden.net/wiki/Focus_Band#Effect) | [Status and action order](mechanics.md#status-and-action-order), [Survival after confusion damage](regressions.md#survival-after-confusion-damage) |
| [Focus Sash](https://bulbapedia.bulbagarden.net/wiki/Focus_Sash) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Focus Sash#Effect](https://bulbapedia.bulbagarden.net/wiki/Focus_Sash#Effect) | [Status and action order](mechanics.md#status-and-action-order), [Survival after confusion damage](regressions.md#survival-after-confusion-damage) |
| [Foresight (move)](https://bulbapedia.bulbagarden.net/wiki/Foresight_(move)) | [Replacement effects](mechanics.md#replacement-effects) |
| [Foresight (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Foresight_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Freeze (status condition)](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Freeze (status condition)#Effect](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)#Effect) | [Status and action order](mechanics.md#status-and-action-order), [Weather in battle](mechanics.md#weather-in-battle) |
| [Friend Ball](https://bulbapedia.bulbagarden.net/wiki/Friend_Ball) | [Capture rates](mechanics.md#capture-rates) |
| [Gluttony (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Gluttony_(Ability)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Grip Claw#Effect](https://bulbapedia.bulbagarden.net/wiki/Grip_Claw#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Guard Spec.#Effect](https://bulbapedia.bulbagarden.net/wiki/Guard_Spec.#Effect) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Gyro Ball (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Gyro_Ball_(move)#Effect) | [Gyro Ball power](regressions.md#gyro-ball-power) |
| [Hail (weather condition)](https://bulbapedia.bulbagarden.net/wiki/Hail_(weather_condition)) | [Map weather](mechanics.md#map-weather), [Weather in battle](mechanics.md#weather-in-battle) |
| [Harvest (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Harvest_(Ability)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Haze (move)](https://bulbapedia.bulbagarden.net/wiki/Haze_(move)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Haze (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Haze_(move)#Effect) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Heal Ball](https://bulbapedia.bulbagarden.net/wiki/Heal_Ball) | [Capture rates](mechanics.md#capture-rates) |
| [Heal Bell (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Heal_Bell_(move)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Heat Rock](https://bulbapedia.bulbagarden.net/wiki/Heat_Rock) | [Weather in battle](mechanics.md#weather-in-battle) |
| [High Jump Kick (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/High_Jump_Kick_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Honey Gather (Ability)](https://bulbapedia.bulbagarden.net/wiki/Honey_Gather_(Ability)) | [Ability controls](mechanics.md#ability-controls) |
| [Honey Gather (Ability)#Outside of battle](https://bulbapedia.bulbagarden.net/wiki/Honey_Gather_(Ability)#Outside_of_battle) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [Hurricane (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Hurricane_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion), [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy) |
| [Hustle (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Hustle_(Ability)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Hyper Beam (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Hyper_Beam_(move)#Effect) | [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Hyper Beam (move)#Generation II](https://bulbapedia.bulbagarden.net/wiki/Hyper_Beam_(move)#Generation_II) | [Status and action order](mechanics.md#status-and-action-order) |
| [Icy Rock](https://bulbapedia.bulbagarden.net/wiki/Icy_Rock) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Infiltrator](https://bulbapedia.bulbagarden.net/wiki/Infiltrator) | [Transform and target selection](regressions.md#transform-and-target-selection) |
| [Infiltrator (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Infiltrator_(Ability)#Effect) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat), [Item ownership](mechanics.md#item-ownership), [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Innards Out (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Innards_Out_(Ability)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Intimidate (Ability)](https://bulbapedia.bulbagarden.net/wiki/Intimidate_(Ability)) | [Replacement effects](mechanics.md#replacement-effects) |
| [Inverse Battle](https://bulbapedia.bulbagarden.net/wiki/Inverse_Battle) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat), [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Iron Ball](https://bulbapedia.bulbagarden.net/wiki/Iron_Ball) | [Entry hazards](mechanics.md#entry-hazards) |
| [Iron Barbs (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Iron_Barbs_(Ability)#Effect) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [Jaboca Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Jaboca_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Kanto Safari Zone#Generation I](https://bulbapedia.bulbagarden.net/wiki/Kanto_Safari_Zone#Generation_I) | [Special wild battles](mechanics.md#special-wild-battles) |
| [Kee Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Kee_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Defense Berries behind a substitute](regressions.md#defense-berries-behind-a-substitute) |
| [Knock Off (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Knock_Off_(move)#Effect) | [Item loss through a substitute](regressions.md#item-loss-through-a-substitute), [Item ownership](mechanics.md#item-ownership) |
| [Lagging Tail#Effect](https://bulbapedia.bulbagarden.net/wiki/Lagging_Tail#Effect) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [Lansat Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Lansat_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Leaf Guard (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Leaf_Guard_(Ability)#Effect) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Leech Seed (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Leech_Seed_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Leftovers](https://bulbapedia.bulbagarden.net/wiki/Leftovers) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Leppa Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Leppa_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Liechi Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Liechi_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Life Orb](https://bulbapedia.bulbagarden.net/wiki/Life_Orb) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Life Orb#Effect](https://bulbapedia.bulbagarden.net/wiki/Life_Orb#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Light Clay#Effect](https://bulbapedia.bulbagarden.net/wiki/Light_Clay#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Light Screen (move)#Generation II](https://bulbapedia.bulbagarden.net/wiki/Light_Screen_(move)#Generation_II) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Liquid Ooze (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Liquid_Ooze_(Ability)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Knockouts and replacements](mechanics.md#knockouts-and-replacements), [Leech Seed](regressions.md#leech-seed) |
| [Loaded Dice](https://bulbapedia.bulbagarden.net/wiki/Loaded_Dice) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Lum Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Lum_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Macho Brace](https://bulbapedia.bulbagarden.net/wiki/Macho_Brace) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Macho Brace#Effect](https://bulbapedia.bulbagarden.net/wiki/Macho_Brace#Effect) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Magic Guard (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) | [Crash damage with Magic Guard](regressions.md#crash-damage-with-magic-guard), [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn), [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Leech Seed](regressions.md#leech-seed), [Magic Guard against Aftermath](regressions.md#magic-guard-against-aftermath), [Status and action order](mechanics.md#status-and-action-order) |
| [Mail](https://bulbapedia.bulbagarden.net/wiki/Mail) | [Items and field conditions](mechanics.md#items-and-field-conditions), [Mail and Knock Off](mechanics.md#mail-and-knock-off) |
| [Maranga Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Maranga_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Defense Berries behind a substitute](regressions.md#defense-berries-behind-a-substitute) |
| [Mean Look (move)](https://bulbapedia.bulbagarden.net/wiki/Mean_Look_(move)) | [Battle results](mechanics.md#battle-results) |
| [Mega Sol (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Mega_Sol_(Ability)#Effect) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Mental Herb](https://bulbapedia.bulbagarden.net/wiki/Mental_Herb) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Minimize (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Minimize_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Mirror Coat (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Mirror_Coat_(move)#Effect) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat) |
| [Mold Breaker (Ability)](https://bulbapedia.bulbagarden.net/wiki/Mold_Breaker_(Ability)) | [Entry hazards](mechanics.md#entry-hazards) |
| [Move category](https://bulbapedia.bulbagarden.net/wiki/Move_category) | [Game options](mechanics.md#game-options) |
| [Multistrike move](https://bulbapedia.bulbagarden.net/wiki/Multistrike_move) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Multistrike move#Effect](https://bulbapedia.bulbagarden.net/wiki/Multistrike_move#Effect) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Natural Cure (Ability)](https://bulbapedia.bulbagarden.net/wiki/Natural_Cure_(Ability)) | [Battle results](mechanics.md#battle-results) |
| [Natural Cure (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Natural_Cure_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Natural Cure (Ability)#Generations IV to VII](https://bulbapedia.bulbagarden.net/wiki/Natural_Cure_(Ability)#Generations_IV_to_VII) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [No Guard (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/No_Guard_(Ability)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Non-volatile status condition](https://bulbapedia.bulbagarden.net/wiki/Non-volatile_status_condition) | [Status and action order](mechanics.md#status-and-action-order) |
| [Oran Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Oran_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Own Tempo (Ability)](https://bulbapedia.bulbagarden.net/wiki/Own_Tempo_(Ability)) | [Replacement effects](mechanics.md#replacement-effects) |
| [Pain Split (move)](https://bulbapedia.bulbagarden.net/wiki/Pain_Split_(move)) | [Pain Split](regressions.md#pain-split) |
| [Pain Split (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Pain_Split_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Paralysis (status condition)](https://bulbapedia.bulbagarden.net/wiki/Paralysis_(status_condition)) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Parental Bond (Ability)](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Parental Bond (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)#Effect) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat), [Parental Bond after a substitute breaks](regressions.md#parental-bond-after-a-substitute-breaks), [Parental Bond and an intact substitute](regressions.md#parental-bond-and-an-intact-substitute) |
| [Pay Day (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Pay_Day_(move)#Effect) | [Pay Day](mechanics.md#pay-day) |
| [Perish Song (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Perish_Song_(move)#Effect) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [Petal Dance (move)](https://bulbapedia.bulbagarden.net/wiki/Petal_Dance_(move)) | [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Pickpocket (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Pickpocket_(Ability)#Effect) | [Item loss through a substitute](regressions.md#item-loss-through-a-substitute) |
| [Pickpocket (Ability)#In battle](https://bulbapedia.bulbagarden.net/wiki/Pickpocket_(Ability)#In_battle) | [Item ownership](mechanics.md#item-ownership) |
| [Pickup (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Pickup (Ability)#In battle](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#In_battle) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Pickup after the turn of use](regressions.md#pickup-after-the-turn-of-use) |
| [Pickup (Ability)#Outside of battle](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#Outside_of_battle) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [Poison (status condition)](https://bulbapedia.bulbagarden.net/wiki/Poison_(status_condition)) | [Moves and turns](mechanics.md#moves-and-turns), [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Poison (status condition)#Effect](https://bulbapedia.bulbagarden.net/wiki/Poison_(status_condition)#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Poison Heal (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Poison_Heal_(Ability)#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Poison Point (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Poison_Point_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Poison Touch (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Poison_Touch_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Pok%C3%A9mon Storage System](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9mon_Storage_System) | [Capture rates](mechanics.md#capture-rates) |
| [Pok%C3%A9mon Tower](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9mon_Tower) | [Special wild battles](mechanics.md#special-wild-battles) |
| [Power Gem (move)](https://bulbapedia.bulbagarden.net/wiki/Power_Gem_(move)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Power Herb](https://bulbapedia.bulbagarden.net/wiki/Power_Herb) | [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Power item](https://bulbapedia.bulbagarden.net/wiki/Power_item) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Power item#Effect](https://bulbapedia.bulbagarden.net/wiki/Power_item#Effect) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [PP](https://bulbapedia.bulbagarden.net/wiki/PP) | [Moves and turns](mechanics.md#moves-and-turns) |
| [PP Up](https://bulbapedia.bulbagarden.net/wiki/PP_Up) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [Prankster (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Prankster_(Ability)#Effect) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [Pressure (Ability)](https://bulbapedia.bulbagarden.net/wiki/Pressure_(Ability)) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [Pressure (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Pressure_(Ability)#Effect) | [Pressure and the entire field](regressions.md#pressure-and-the-entire-field) |
| [Priority](https://bulbapedia.bulbagarden.net/wiki/Priority) | [Moves and turns](mechanics.md#moves-and-turns), [Priority and Speed](mechanics.md#priority-and-speed) |
| [Protect (move)](https://bulbapedia.bulbagarden.net/wiki/Protect_(move)) | [Protection and survival](mechanics.md#protection-and-survival) |
| [Protective Pads#Effect](https://bulbapedia.bulbagarden.net/wiki/Protective_Pads#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Status and action order](mechanics.md#status-and-action-order) |
| [Psystrike (move)](https://bulbapedia.bulbagarden.net/wiki/Psystrike_(move)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Psystrike (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Psystrike_(move)#Effect) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat), [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Pursuit (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Pursuit_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion), [Replacement effects](mechanics.md#replacement-effects) |
| [Quick Draw (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Quick_Draw_(Ability)#Effect) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [Rattled (Ability)](https://bulbapedia.bulbagarden.net/wiki/Rattled_(Ability)) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Recall](https://bulbapedia.bulbagarden.net/wiki/Recall) | [Moves and turns](mechanics.md#moves-and-turns), [Priority and Speed](mechanics.md#priority-and-speed) |
| [Reckless (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Reckless_(Ability)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Recover (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Recover_(move)#Effect) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Red Card#Effect](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) | [Red Card after a switch move](regressions.md#red-card-after-a-switch-move), [Red Card before recoil and recovery](regressions.md#red-card-before-recoil-and-recovery), [Replacement effects](mechanics.md#replacement-effects) |
| [Reflect (move)#Generation II](https://bulbapedia.bulbagarden.net/wiki/Reflect_(move)#Generation_II) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Rest (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Rest_(move)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Return (move)](https://bulbapedia.bulbagarden.net/wiki/Return_(move)) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Roaming Pok%C3%A9mon#Generation II](https://bulbapedia.bulbagarden.net/wiki/Roaming_Pok%C3%A9mon#Generation_II) | [Special wild battles](mechanics.md#special-wild-battles) |
| [Roar (move)](https://bulbapedia.bulbagarden.net/wiki/Roar_(move)) | [Special wild battles](mechanics.md#special-wild-battles) |
| [Rock Head (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Rock_Head_(Ability)#Effect) | [Crash damage with Magic Guard](regressions.md#crash-damage-with-magic-guard), [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Rocky Helmet#Effect](https://bulbapedia.bulbagarden.net/wiki/Rocky_Helmet#Effect) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [Roost (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Roost_(move)#Effect) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Rowap Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Rowap_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Safeguard (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Safeguard_(move)#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn), [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Safeguard (move)#Generation V onwards](https://bulbapedia.bulbagarden.net/wiki/Safeguard_(move)#Generation_V_onwards) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Safety Goggles](https://bulbapedia.bulbagarden.net/wiki/Safety_Goggles) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Sand Force (Ability)](https://bulbapedia.bulbagarden.net/wiki/Sand_Force_(Ability)) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Sand Stream (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Sand_Stream_(Ability)#Effect) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Sand Veil (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Sand_Veil_(Ability)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Sandstorm (weather condition)](https://bulbapedia.bulbagarden.net/wiki/Sandstorm_(weather_condition)) | [Map weather](mechanics.md#map-weather) |
| [Scrappy (Ability)](https://bulbapedia.bulbagarden.net/wiki/Scrappy_(Ability)) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Scrappy (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Scrappy_(Ability)#Effect) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat) |
| [Screen Cleaner (Ability)](https://bulbapedia.bulbagarden.net/wiki/Screen_Cleaner_(Ability)) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Set-damage move](https://bulbapedia.bulbagarden.net/wiki/Set-damage_move) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat) |
| [Shed Skin (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Shed_Skin_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Sheer Force (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Sheer_Force_(Ability)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Shell Bell](https://bulbapedia.bulbagarden.net/wiki/Shell_Bell) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Shell Bell#Effect](https://bulbapedia.bulbagarden.net/wiki/Shell_Bell#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Shield Dust (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Shield_Dust_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Sitrus Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Sitrus_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Sketch (move)](https://bulbapedia.bulbagarden.net/wiki/Sketch_(move)) | [Replacement effects](mechanics.md#replacement-effects) |
| [Sketch (move)#Generation II](https://bulbapedia.bulbagarden.net/wiki/Sketch_(move)#Generation_II) | [Sketch after Metronome](regressions.md#sketch-after-metronome) |
| [Skill Swap (move)](https://bulbapedia.bulbagarden.net/wiki/Skill_Swap_(move)) | [Skill Swap](regressions.md#skill-swap) |
| [Sleep (status condition)](https://bulbapedia.bulbagarden.net/wiki/Sleep_(status_condition)) | [Moves and turns](mechanics.md#moves-and-turns), [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Sleep (status condition)#Generation VI onwards](https://bulbapedia.bulbagarden.net/wiki/Sleep_(status_condition)#Generation_VI_onwards) | [Status and action order](mechanics.md#status-and-action-order) |
| [Sleep Talk (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Sleep_Talk_(move)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Smooth Rock](https://bulbapedia.bulbagarden.net/wiki/Smooth_Rock) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Snow Cloak (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Snow_Cloak_(Ability)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Snow#Effects](https://bulbapedia.bulbagarden.net/wiki/Snow#Effects) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Solar Beam (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Solar_Beam_(move)#Effect) | [Solar Beam in adverse weather](regressions.md#solar-beam-in-adverse-weather), [Weather in battle](mechanics.md#weather-in-battle) |
| [Solar Power (Ability)](https://bulbapedia.bulbagarden.net/wiki/Solar_Power_(Ability)) | [Weather in battle](mechanics.md#weather-in-battle) |
| [Soundproof (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Soundproof_(Ability)#Effect) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [Spikes (move)](https://bulbapedia.bulbagarden.net/wiki/Spikes_(move)) | [Entry hazards](mechanics.md#entry-hazards), [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [Starf Berry#Effect](https://bulbapedia.bulbagarden.net/wiki/Starf_Berry#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Stat](https://bulbapedia.bulbagarden.net/wiki/Stat) | [Game options](mechanics.md#game-options) |
| [Stat modifier#Stage multipliers](https://bulbapedia.bulbagarden.net/wiki/Stat_modifier#Stage_multipliers) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Stat#Accuracy](https://bulbapedia.bulbagarden.net/wiki/Stat#Accuracy) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Stat#Speed](https://bulbapedia.bulbagarden.net/wiki/Stat#Speed) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [Steadfast (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Steadfast_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order) |
| [Sticky Hold (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Sticky_Hold_(Ability)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Sticky Hold (Ability)#In battle](https://bulbapedia.bulbagarden.net/wiki/Sticky_Hold_(Ability)#In_battle) | [Item ownership](mechanics.md#item-ownership) |
| [Struggle (move)](https://bulbapedia.bulbagarden.net/wiki/Struggle_(move)) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Sturdy (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Sturdy_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order), [Survival after confusion damage](regressions.md#survival-after-confusion-damage) |
| [Substitute (move)](https://bulbapedia.bulbagarden.net/wiki/Substitute_(move)) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Substitute (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Substitute_(move)#Effect) | [Item ownership](mechanics.md#item-ownership) |
| [Suction Cups (Ability)](https://bulbapedia.bulbagarden.net/wiki/Suction_Cups_(Ability)) | [Replacement effects](mechanics.md#replacement-effects) |
| [Suction Cups (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Suction_Cups_(Ability)#Effect) | [Suction Cups and the Eject Button](regressions.md#suction-cups-and-the-eject-button) |
| [Swagger (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Swagger_(move)#Effect) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [Switching](https://bulbapedia.bulbagarden.net/wiki/Switching) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Synchronize (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Effect) | [Status and action order](mechanics.md#status-and-action-order), [Synchronize through a substitute](regressions.md#synchronize-through-a-substitute) |
| [Synchronize (Ability)#Generation V onward](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Generation_V_onward) | [Entry hazards](mechanics.md#entry-hazards) |
| [Take Down (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Take_Down_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Tangled Feet (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Tangled_Feet_(Ability)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Teleport (move)](https://bulbapedia.bulbagarden.net/wiki/Teleport_(move)) | [Special wild battles](mechanics.md#special-wild-battles) |
| [Thief (move)](https://bulbapedia.bulbagarden.net/wiki/Thief_(move)) | [Battle results](mechanics.md#battle-results) |
| [Thief (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Thief_(move)#Effect) | [Item loss through a substitute](regressions.md#item-loss-through-a-substitute) |
| [Thief (move)#Generation V](https://bulbapedia.bulbagarden.net/wiki/Thief_(move)#Generation_V) | [Item ownership](mechanics.md#item-ownership) |
| [Thrash (move)](https://bulbapedia.bulbagarden.net/wiki/Thrash_(move)) | [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Thunder (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Thunder_(move)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion), [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy) |
| [Toxic Orb#Effect](https://bulbapedia.bulbagarden.net/wiki/Toxic_Orb#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Toxic Spikes (move)#Generations V onwards](https://bulbapedia.bulbagarden.net/wiki/Toxic_Spikes_(move)#Generations_V_onwards) | [Entry hazards](mechanics.md#entry-hazards) |
| [Transform (move)#Items](https://bulbapedia.bulbagarden.net/wiki/Transform_(move)#Items) | [Quick Powder on a copy of Ditto](regressions.md#quick-powder-on-a-copy-of-ditto) |
| [Trick (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Trick_(move)#Effect) | [Item ownership](mechanics.md#item-ownership) |
| [Trick Room (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Trick_Room_(move)#Effect) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Type-enhancing item](https://bulbapedia.bulbagarden.net/wiki/Type-enhancing_item) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [U-turn (move)](https://bulbapedia.bulbagarden.net/wiki/U-turn_(move)) | [Replacement effects](mechanics.md#replacement-effects) |
| [U-turn (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/U-turn_(move)#Effect) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat) |
| [Unaware (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Unaware_(Ability)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Unburden (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Unburden_(Ability)#Effect) | [Item ownership](mechanics.md#item-ownership), [Unburden after item loss](regressions.md#unburden-after-item-loss), [Unburden after item receipt](regressions.md#unburden-after-item-receipt) |
| [Unnerve (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Unnerve_(Ability)#Effect) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [Weak Armor (Ability)](https://bulbapedia.bulbagarden.net/wiki/Weak_Armor_(Ability)) | [More than one hit](mechanics.md#more-than-one-hit) |
| [Weather#In battle](https://bulbapedia.bulbagarden.net/wiki/Weather#In_battle) | [Weather in battle](mechanics.md#weather-in-battle) |
| [White Herb#Effect](https://bulbapedia.bulbagarden.net/wiki/White_Herb#Effect) | [Replacement effects](mechanics.md#replacement-effects) |
| [Wide Lens#Effect](https://bulbapedia.bulbagarden.net/wiki/Wide_Lens#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Wild Charge (move)#Effect](https://bulbapedia.bulbagarden.net/wiki/Wild_Charge_(move)#Effect) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Wonder Skin (Ability)#Effect](https://bulbapedia.bulbagarden.net/wiki/Wonder_Skin_(Ability)#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |
| [Zap Cannon (move)](https://bulbapedia.bulbagarden.net/wiki/Zap_Cannon_(move)) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [Zoom Lens#Effect](https://bulbapedia.bulbagarden.net/wiki/Zoom_Lens#Effect) | [Accuracy and evasion](mechanics.md#accuracy-and-evasion) |

## Cartridge tests

| Source | Test or rule |
| --- | --- |
| [Champions entry 375](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A376:I376) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [Champions entry 376](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A377:I377) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [Champions entry 412](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A413:I413) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results) |
| [Champions entry 431](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A432:I432) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [Champions entry 432](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A433:I433) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [Champions entry 433](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A434:I434) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [Champions entry 471](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A472:I472) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [Champions entry 495](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A496:I496) | [Flash Fire after a change of ability](regressions.md#flash-fire-after-a-change-of-ability), [Transform and Sketch](cartridge-audit.md#transform-and-sketch) |
| [Linathan's Battle Mechanics Mega List](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0) | [Cartridge test results](cartridge-audit.md#cartridge-test-results), [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [notes](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=836431823) | [Cartridge test results](cartridge-audit.md#cartridge-test-results) |
| [SV entry 113](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A114:I114) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 115](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A116:I116) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results), [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence), [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes) |
| [SV entry 121](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A122:I122) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SV entry 129](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A130:I130) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SV entry 139](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A140:I140) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [SV entry 140](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A141:I141) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [SV entry 176](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A177:I177) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results) |
| [SV entry 187](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A188:I188) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 202](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A203:I203) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 207](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A208:I208) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results), [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes) |
| [SV entry 225](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A226:I226) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [SV entry 226](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A227:I227) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [SV entry 260](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A261:I261) | [Magnitude and Defense Curl](cartridge-audit.md#magnitude-and-defense-curl) |
| [SV entry 271](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A272:I272) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks), [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 279](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A280:I280) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SV entry 282](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A283:I283) | [Transform and Sketch](cartridge-audit.md#transform-and-sketch) |
| [SV entry 288](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A289:I289) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 3](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A4:I4) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 30](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A31:I31) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [SV entry 310](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A311:I311) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results), [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes) |
| [SV entry 33](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A34:I34) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 345](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A346:I346) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SV entry 354](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A355:I355) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [SV entry 393](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A394:I394) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results), [Moxie after Future Sight](regressions.md#moxie-after-future-sight), [Who gets credit for Future Sight](cartridge-audit.md#who-gets-credit-for-future-sight) |
| [SV entry 397](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A398:I398) | [A second Leech Seed message](regressions.md#a-second-leech-seed-message), [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results) |
| [SV entry 413](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A414:I414) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results) |
| [SV entry 426](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A427:I427) | [Transform and Sketch](cartridge-audit.md#transform-and-sketch) |
| [SV entry 49](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A50:I50) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 491](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A492:I492) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results) |
| [SV entry 57](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A58:I58) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SV entry 58](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A59:I59) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SV entry 71](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A72:I72) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks) |
| [SV entry 79](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A80:I80) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results), [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SV entry 83](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A84:I84) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SV entry 85](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A86:I86) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |
| [SwSh / SV entry 29](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A30:I30) | [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [SwSh entry 35](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A36:I36) | [Pay Day and Sheer Force](cartridge-audit.md#pay-day-and-sheer-force) |
| [terms](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=1420058923) | [Cartridge test results](cartridge-audit.md#cartridge-test-results) |
| [USUM entry 220](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A221:I221) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks), [Magnitude and Defense Curl](cartridge-audit.md#magnitude-and-defense-curl) |
| [USUM entry 231](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A232:I232) | [Magnitude and Defense Curl](cartridge-audit.md#magnitude-and-defense-curl) |
| [USUM entry 316](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A317:I317) | [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results) |
| [USUM entry 317](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A318:I318) | [Controls and passing checks](cartridge-audit.md#controls-and-passing-checks) |

## Game code and revisions

| Source | Test or rule |
| --- | --- |
| [`constants/battle_constants.asm#L151-L155`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/battle_constants.asm#L151-L155) | [Special wild battles](mechanics.md#special-wild-battles) |
| [`constants/battle_constants.asm#L360-L376`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/battle_constants.asm#L360-L376) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`constants/battle_constants.asm#L61-L67`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/battle_constants.asm#L61-L67) | [Choice items and the selected move](regressions.md#choice-items-and-the-selected-move) |
| [`constants/item_data_constants.asm#L43-L46`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/item_data_constants.asm#L43-L46) | [Wild items and the bag](mechanics.md#wild-items-and-the-bag) |
| [`constants/pokemon_data_constants.asm#L419-L426`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/pokemon_data_constants.asm#L419-L426) | [Friendship and time](mechanics.md#friendship-and-time) |
| [`constants/pokemon_data_constants.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/pokemon_data_constants.asm) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [`constants/ram_constants.asm#L114-L128`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/ram_constants.asm#L114-L128) | [Cable Club](mechanics.md#cable-club) |
| [`constants/serial_constants.asm#L46-L75`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/serial_constants.asm#L46-L75) | [Cable Club](mechanics.md#cable-club) |
| [`constants/serial_constants.asm#L8-L37`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/serial_constants.asm#L8-L37) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`constants/trainer_constants.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/trainer_constants.asm) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [`data/abilities/descriptions.asm#L530-L533`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/abilities/descriptions.asm#L530-L533) | [Unburden after item loss](regressions.md#unburden-after-item-loss) |
| [`data/abilities/descriptions.asm#L585-L588`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/abilities/descriptions.asm#L585-L588) | [Magic Guard against Aftermath](regressions.md#magic-guard-against-aftermath) |
| [`data/battle/affection_thresholds.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/battle/affection_thresholds.asm) | [Game options](mechanics.md#game-options) |
| [`data/events/happiness_changes.asm#L1-L6`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/events/happiness_changes.asm#L1-L6) | [Friendship and time](mechanics.md#friendship-and-time) |
| [`data/items/attributes.asm#L144-L145`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L144-L145) | [Cud Chew](regressions.md#cud-chew) |
| [`data/items/attributes.asm#L154-L165`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/items/attributes.asm#L154-L165) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`data/items/attributes.asm#L192-L193`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L192-L193) | [Game rules for Berries](mechanics.md#game-rules-for-berries) |
| [`data/items/attributes.asm#L301`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L301) | [Protection and survival](mechanics.md#protection-and-survival) |
| [`data/items/attributes.asm#L308-L337`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L308-L337) | [Flinching and the target item](regressions.md#flinching-and-the-target-item) |
| [`data/items/attributes.asm#L372-L373`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L372-L373) | [Flinching and the target item](regressions.md#flinching-and-the-target-item) |
| [`data/items/attributes.asm#L411-L415`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L411-L415) | [Choice items and the selected move](regressions.md#choice-items-and-the-selected-move) |
| [`data/items/attributes.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm) | [Bag items](mechanics.md#bag-items), [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [`data/items/descriptions.asm#L696-L698`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/descriptions.asm#L696-L698) | [Everstone and the evolution method](regressions.md#everstone-and-the-evolution-method), [Everstone](mechanics.md#everstone) |
| [`data/items/edible_berries.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/edible_berries.asm) | [Game rules for Berries](mechanics.md#game-rules-for-berries) |
| [`data/items/effects.asm#L83-L95`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/effects.asm#L83-L95) | [Bag items](mechanics.md#bag-items) |
| [`data/items/pickup_items.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/pickup_items.asm) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [`data/maps/maps.asm#L291-L330`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/maps/maps.asm#L291-L330) | [Locations](mechanics.md#locations) |
| [`data/maps/maps.asm#L321`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/maps/maps.asm#L321) | [Locations](mechanics.md#locations) |
| [`data/maps/maps.asm#L642-L646`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/maps/maps.asm#L642-L646) | [Locations](mechanics.md#locations) |
| [`data/moves/abnormal_contact_moves.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/abnormal_contact_moves.asm) | [More than one hit](mechanics.md#more-than-one-hit) |
| [`data/moves/descriptions.asm#L1084-L1087`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/descriptions.asm#L1084-L1087) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [`data/moves/descriptions.asm#L760-L778`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/descriptions.asm#L760-L778) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [`data/moves/descriptions.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/descriptions.asm) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [`data/moves/effects.asm#L1060-L1086`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1060-L1086) | [Pressure and the entire field](regressions.md#pressure-and-the-entire-field) |
| [`data/moves/effects.asm#L1203-L1210`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1203-L1210) | [Skill Swap](regressions.md#skill-swap) |
| [`data/moves/effects.asm#L1276-L1299`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1276-L1299) | [Bug Bite against a substitute](regressions.md#bug-bite-against-a-substitute) |
| [`data/moves/effects.asm#L1445-L1453`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1445-L1453) | [Pain Split](regressions.md#pain-split) |
| [`data/moves/effects.asm#L1538-L1545`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1538-L1545) | [Berry use during Thief](regressions.md#berry-use-during-thief) |
| [`data/moves/effects.asm#L1601-L1620`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1601-L1620) | [Pressure and the entire field](regressions.md#pressure-and-the-entire-field) |
| [`data/moves/effects.asm#L1891-L1904`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1891-L1904) | [Pressure and the entire field](regressions.md#pressure-and-the-entire-field) |
| [`data/moves/effects.asm#L2011-L2015`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L2011-L2015) | [Solar Beam in adverse weather](regressions.md#solar-beam-in-adverse-weather) |
| [`data/moves/effects.asm#L2026-L2043`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L2026-L2043) | [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy) |
| [`data/moves/effects.asm`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/effects.asm) | [Magnitude and Defense Curl](cartridge-audit.md#magnitude-and-defense-curl) |
| [`data/moves/magnitude_power.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/magnitude_power.asm) | [Magnitude and Rollout](mechanics.md#magnitude-and-rollout) |
| [`data/moves/metronome_exception_moves.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/metronome_exception_moves.asm) | [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [`data/moves/moves.asm#L246-L250`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/moves.asm#L246-L250) | [Secondary effects](mechanics.md#secondary-effects) |
| [`data/moves/moves.asm#L307`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/moves.asm#L307) | [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy) |
| [`data/moves/reversal_power.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/reversal_power.asm) | [Reversal and Hidden Power](mechanics.md#reversal-and-hidden-power) |
| [`data/pokemon/base_stats/ekans.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/ekans.asm) | [Explosion after Unnerve ends](regressions.md#explosion-after-unnerve-ends) |
| [`data/pokemon/base_stats/golduck.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/golduck.asm) | [Damp on the user of Explosion](regressions.md#damp-on-the-user-of-explosion) |
| [`data/pokemon/base_stats/mew.asm#L21`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/mew.asm#L21) | [Explosion after Unnerve ends](regressions.md#explosion-after-unnerve-ends), [Transform and target selection](regressions.md#transform-and-target-selection) |
| [`data/pokemon/base_stats/mew.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/mew.asm) | [Damp on the user of Explosion](regressions.md#damp-on-the-user-of-explosion) |
| [`data/pokemon/body_data.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/body_data.asm) | [Low Kick and weight](mechanics.md#low-kick-and-weight) |
| [`data/pokemon/evolution_moves.asm#L187`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evolution_moves.asm#L187) | [Known moves](mechanics.md#known-moves) |
| [`data/pokemon/evolution_moves.asm#L214`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evolution_moves.asm#L214) | [Cancel an evolution](mechanics.md#cancel-an-evolution) |
| [`data/pokemon/evolution_moves.asm#L287`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evolution_moves.asm#L287) | [Critical hits and evolution](mechanics.md#critical-hits-and-evolution) |
| [`data/pokemon/evos_attacks.asm#L2392`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L2392) | [Known moves](mechanics.md#known-moves) |
| [`data/pokemon/evos_attacks.asm#L2896-L2899`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L2896-L2899) | [Friendship and time](mechanics.md#friendship-and-time) |
| [`data/pokemon/evos_attacks.asm#L3240-L3262`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L3240-L3262) | [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy) |
| [`data/pokemon/evos_attacks.asm#L3282-L3286`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L3282-L3286) | [Transform and target selection](regressions.md#transform-and-target-selection) |
| [`data/pokemon/evos_attacks.asm#L5315-L5321`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L5315-L5321) | [Known moves](mechanics.md#known-moves) |
| [`data/pokemon/evos_attacks.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm) | [Trade evolution](mechanics.md#trade-evolution) |
| [`data/text/battle.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/text/battle.asm) | [Moves and turns](mechanics.md#moves-and-turns) |
| [`data/text/battle.asm`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/text/battle.asm) | [Rules for the comparison](catalog-audit.md#rules-for-the-comparison) |
| [`data/trainers/attributes.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/trainers/attributes.asm) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [`engine/battle/abilities.asm#L1197-L1204`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1197-L1204) | [Unburden after item loss](regressions.md#unburden-after-item-loss), [Unburden after item receipt](regressions.md#unburden-after-item-receipt) |
| [`engine/battle/abilities.asm#L1381-L1401`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1381-L1401) | [Cud Chew with Leppa Berry](regressions.md#cud-chew-with-leppa-berry) |
| [`engine/battle/abilities.asm#L1459-L1499`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1459-L1499) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [`engine/battle/abilities.asm#L1461-L1500`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1461-L1500) | [Pickup after the turn of use](regressions.md#pickup-after-the-turn-of-use) |
| [`engine/battle/abilities.asm#L2297-L2334`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2297-L2334) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [`engine/battle/abilities.asm#L2297-L2378`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2297-L2378) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [`engine/battle/abilities.asm#L2343-L2349`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2343-L2349) | [Honey Gather at the level limits](regressions.md#honey-gather-at-the-level-limits), [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [`engine/battle/abilities.asm#L2350-L2364`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2350-L2364) | [Honey Gather at the level limits](regressions.md#honey-gather-at-the-level-limits) |
| [`engine/battle/abilities.asm#L2380-L2388`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2380-L2388) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [`engine/battle/abilities.asm#L535-L552`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L535-L552) | [Berserk after the last hit](regressions.md#berserk-after-the-last-hit) |
| [`engine/battle/abilities.asm#L554-L565`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L554-L565) | [Moxie after Future Sight](regressions.md#moxie-after-future-sight) |
| [`engine/battle/abilities.asm#L594-L609`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L594-L609) | [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [`engine/battle/abilities.asm#L594-L610`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L594-L610) | [Magic Guard against Aftermath](regressions.md#magic-guard-against-aftermath) |
| [`engine/battle/abilities.asm#L733-L745`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L733-L745) | [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [`engine/battle/abilities.asm#L814-L827`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L814-L827) | [Synchronize and the random check](regressions.md#synchronize-and-the-random-check) |
| [`engine/battle/abilities.asm#L814-L877`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L814-L877) | [Synchronize through a substitute](regressions.md#synchronize-through-a-substitute) |
| [`engine/battle/abilities.asm#L851-L876`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L851-L876) | [Synchronize and the random check](regressions.md#synchronize-and-the-random-check) |
| [`engine/battle/abilities.asm#L871-L876`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L871-L876) | [Synchronize before the Lum Berry message](regressions.md#synchronize-before-the-lum-berry-message) |
| [`engine/battle/abilities.asm#L909-L917`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L909-L917) | [Damp on the user of Explosion](regressions.md#damp-on-the-user-of-explosion) |
| [`engine/battle/ai/switch.asm#L48-L63`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/ai/switch.asm#L48-L63) | [Trainer switch choices](regressions.md#trainer-switch-choices) |
| [`engine/battle/core.asm#L1031-L1078`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1031-L1078) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/battle/core.asm#L1715-L1755`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1715-L1755) | [Berserk after the last hit](regressions.md#berserk-after-the-last-hit) |
| [`engine/battle/core.asm#L1750-L1755`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1750-L1755) | [Berry use during Thief](regressions.md#berry-use-during-thief) |
| [`engine/battle/core.asm#L1757-L1770`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1757-L1770) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [`engine/battle/core.asm#L1757-L1772`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1757-L1772) | [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [`engine/battle/core.asm#L1824-L1851`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1824-L1851) | [Enigma Berry at zero HP](regressions.md#enigma-berry-at-zero-hp) |
| [`engine/battle/core.asm#L2156-L2172`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2156-L2172) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [`engine/battle/core.asm#L2236-L2251`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2236-L2251) | [Pay Day after capture and in the Battle Tower](regressions.md#pay-day-after-capture-and-in-the-battle-tower) |
| [`engine/battle/core.asm#L2477-L2490`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2477-L2490) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [`engine/battle/core.asm#L2631-L2646`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2631-L2646) | [Link results after two final knockouts](regressions.md#link-results-after-two-final-knockouts) |
| [`engine/battle/core.asm#L3011-L3015`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3011-L3015) | [Abilities after a replacement](regressions.md#abilities-after-a-replacement), [Levitate at the start of a link battle](regressions.md#levitate-at-the-start-of-a-link-battle) |
| [`engine/battle/core.asm#L3026-L3043`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) | [A switch changes the other side](regressions.md#a-switch-changes-the-other-side), [Abilities after a replacement](regressions.md#abilities-after-a-replacement), [Ability and bonus before Transform](regressions.md#ability-and-bonus-before-transform), [Ability records on the two consoles](regressions.md#ability-records-on-the-two-consoles), [Baton Pass and the transferred effects](regressions.md#baton-pass-and-the-transferred-effects), [Levitate at the start of a link battle](regressions.md#levitate-at-the-start-of-a-link-battle), [Link knockouts with damage from an ability](regressions.md#link-knockouts-with-damage-from-an-ability), [Weather and Speed after a switch](regressions.md#weather-and-speed-after-a-switch) |
| [`engine/battle/core.asm#L3030-L3031`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3030-L3031) | [A switch changes the other side](regressions.md#a-switch-changes-the-other-side) |
| [`engine/battle/core.asm#L3049-L3053`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3049-L3053) | [A switch changes the other side](regressions.md#a-switch-changes-the-other-side) |
| [`engine/battle/core.asm#L3101-L3105`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3101-L3105) | [A switch changes the other side](regressions.md#a-switch-changes-the-other-side) |
| [`engine/battle/core.asm#L328-L345`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L328-L345) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [`engine/battle/core.asm#L3401-L3411`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3401-L3411) | [Synchronize and Toxic Spikes](regressions.md#synchronize-and-toxic-spikes), [Toxic Spikes and grounded members](regressions.md#toxic-spikes-and-grounded-members) |
| [`engine/battle/core.asm#L3437-L3453`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3437-L3453) | [Toxic Spikes and grounded members](regressions.md#toxic-spikes-and-grounded-members) |
| [`engine/battle/core.asm#L3476-L3487`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3476-L3487) | [Synchronize and Toxic Spikes](regressions.md#synchronize-and-toxic-spikes) |
| [`engine/battle/core.asm#L348-L374`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L348-L374) | [Explosion after Unnerve ends](regressions.md#explosion-after-unnerve-ends) |
| [`engine/battle/core.asm#L3652-L3667`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3652-L3667) | [Cud Chew](regressions.md#cud-chew) |
| [`engine/battle/core.asm#L3719-L3740`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3719-L3740) | [Cud Chew](regressions.md#cud-chew) |
| [`engine/battle/core.asm#L410-L417`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L410-L417) | [Quick Powder on a copy of Ditto](regressions.md#quick-powder-on-a-copy-of-ditto) |
| [`engine/battle/core.asm#L4838-L4900`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L4838-L4900) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [`engine/battle/core.asm#L5601-L5743`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L5601-L5743) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [`engine/battle/core.asm#L5717-L5722`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L5717-L5722) | [Gorilla Tactics and move selection](regressions.md#gorilla-tactics-and-move-selection) |
| [`engine/battle/core.asm#L5868-L5937`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L5868-L5937) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/battle/core.asm#L630-L690`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L630-L690) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [`engine/battle/core.asm#L6361-L6422`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L6361-L6422) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/battle/core.asm#L6762-L6781`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L6762-L6781) | [Evolution during and after battle](mechanics.md#evolution-during-and-after-battle) |
| [`engine/battle/core.asm#L774-L842`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L774-L842) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [`engine/battle/core.asm#L776-L841`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L776-L841) | [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [`engine/battle/core.asm#L777-L841`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L777-L841) | [Link results after two final knockouts](regressions.md#link-results-after-two-final-knockouts) |
| [`engine/battle/core.asm#L8144-L8185`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8144-L8185) | [Pay Day after capture and in the Battle Tower](regressions.md#pay-day-after-capture-and-in-the-battle-tower) |
| [`engine/battle/core.asm#L8196-L8233`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8196-L8233) | [Link results after two final knockouts](regressions.md#link-results-after-two-final-knockouts), [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/battle/core.asm#L8344-L8373`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8344-L8373) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/battle/core.asm#L8389-L8419`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8389-L8419) | [Special wild battles](mechanics.md#special-wild-battles) |
| [`engine/battle/core.asm#L8461-L8484`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8461-L8484) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/battle/core.asm#L8629-L8648`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8629-L8648) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/battle/core.asm#L869-L890`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L869-L890) | [Suction Cups and the Eject Button](regressions.md#suction-cups-and-the-eject-button) |
| [`engine/battle/core.asm#L8874-L8928`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8874-L8928) | [Map weather](mechanics.md#map-weather) |
| [`engine/battle/effect_commands.asm#L1113-L1152`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1113-L1152) | [Pressure and the entire field](regressions.md#pressure-and-the-entire-field) |
| [`engine/battle/effect_commands.asm#L1148-L1157`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1148-L1157) | [Pressure on a move from Metronome](regressions.md#pressure-on-a-move-from-metronome) |
| [`engine/battle/effect_commands.asm#L1191-L1198`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1191-L1198) | [Choice items after Imposter](regressions.md#choice-items-after-imposter) |
| [`engine/battle/effect_commands.asm#L1203-L1225`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1203-L1225) | [Choice items and the selected move](regressions.md#choice-items-and-the-selected-move), [Gorilla Tactics and move selection](regressions.md#gorilla-tactics-and-move-selection) |
| [`engine/battle/effect_commands.asm#L1230-L1247`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1230-L1247) | [Solar Beam in adverse weather](regressions.md#solar-beam-in-adverse-weather) |
| [`engine/battle/effect_commands.asm#L124-L151`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L124-L151) | [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes), [Magic Bounce](regressions.md#magic-bounce) |
| [`engine/battle/effect_commands.asm#L1267-L1281`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1267-L1281) | [Attack items after Transform](regressions.md#attack-items-after-transform) |
| [`engine/battle/effect_commands.asm#L1374-L1381`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1374-L1381) | [Defense Berries behind a substitute](regressions.md#defense-berries-behind-a-substitute), [Effects after substitute damage](regressions.md#effects-after-substitute-damage), [Item loss through a substitute](regressions.md#item-loss-through-a-substitute), [Pay Day against a substitute](regressions.md#pay-day-against-a-substitute) |
| [`engine/battle/effect_commands.asm#L1388-L1454`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1388-L1454) | [Attack items after Transform](regressions.md#attack-items-after-transform) |
| [`engine/battle/effect_commands.asm#L1458-L1468`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1458-L1468) | [Armor Suit on ordinary Mewtwo](regressions.md#armor-suit-on-ordinary-mewtwo), [Item ownership](mechanics.md#item-ownership) |
| [`engine/battle/effect_commands.asm#L1460-L1479`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1460-L1479) | [Mail and Knock Off](mechanics.md#mail-and-knock-off) |
| [`engine/battle/effect_commands.asm#L1514-L1518`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1514-L1518) | [Armor Suit on ordinary Mewtwo](regressions.md#armor-suit-on-ordinary-mewtwo) |
| [`engine/battle/effect_commands.asm#L1520-L1522`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1520-L1522) | [Armor Suit on ordinary Mewtwo](regressions.md#armor-suit-on-ordinary-mewtwo) |
| [`engine/battle/effect_commands.asm#L195-L204`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L195-L204) | [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes), [Magic Bounce](regressions.md#magic-bounce) |
| [`engine/battle/effect_commands.asm#L2317-L2339`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2317-L2339) | [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy) |
| [`engine/battle/effect_commands.asm#L2519-L2551`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2519-L2551) | [Counter and Mirror Coat](regressions.md#counter-and-mirror-coat) |
| [`engine/battle/effect_commands.asm#L2701-L2703`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2701-L2703) | [Counter and Mirror Coat](regressions.md#counter-and-mirror-coat) |
| [`engine/battle/effect_commands.asm#L2703-L2752`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2703-L2752) | [Affection and survival priority](regressions.md#affection-and-survival-priority) |
| [`engine/battle/effect_commands.asm#L2725-L2752`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2725-L2752) | [Protection and survival](mechanics.md#protection-and-survival), [Survival after confusion damage](regressions.md#survival-after-confusion-damage) |
| [`engine/battle/effect_commands.asm#L2843-L2858`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2843-L2858) | [Crash damage with Magic Guard](regressions.md#crash-damage-with-magic-guard) |
| [`engine/battle/effect_commands.asm#L2957-L2979`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2957-L2979) | [Three critical hits without a level](regressions.md#three-critical-hits-without-a-level) |
| [`engine/battle/effect_commands.asm#L2958-L2979`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2958-L2979) | [Critical hits and evolution](mechanics.md#critical-hits-and-evolution) |
| [`engine/battle/effect_commands.asm#L2973-L2979`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2973-L2979) | [A level on the third critical hit](regressions.md#a-level-on-the-third-critical-hit) |
| [`engine/battle/effect_commands.asm#L3183-L3200`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3183-L3200) | [Wild items and the bag](mechanics.md#wild-items-and-the-bag) |
| [`engine/battle/effect_commands.asm#L3183-L3201`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3183-L3201) | [Battle results](mechanics.md#battle-results) |
| [`engine/battle/effect_commands.asm#L3202-L3211`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3202-L3211) | [Unburden after item loss](regressions.md#unburden-after-item-loss) |
| [`engine/battle/effect_commands.asm#L3283-L3295`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3283-L3295) | [Parental Bond and an intact substitute](regressions.md#parental-bond-and-an-intact-substitute) |
| [`engine/battle/effect_commands.asm#L3283-L3316`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3283-L3316) | [Effects after substitute damage](regressions.md#effects-after-substitute-damage) |
| [`engine/battle/effect_commands.asm#L3345-L3411`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3345-L3411) | [Game rules for Berries](mechanics.md#game-rules-for-berries) |
| [`engine/battle/effect_commands.asm#L3391-L3408`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3391-L3408) | [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [`engine/battle/effect_commands.asm#L3433-L3455`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3433-L3455) | [Parental Bond and an intact substitute](regressions.md#parental-bond-and-an-intact-substitute) |
| [`engine/battle/effect_commands.asm#L3459-L3489`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3459-L3489) | [Flinching and the target item](regressions.md#flinching-and-the-target-item) |
| [`engine/battle/effect_commands.asm#L3602-L3631`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3602-L3631) | [Eject Pack after an Attack boost](regressions.md#eject-pack-after-an-attack-boost) |
| [`engine/battle/effect_commands.asm#L3753-L3756`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3753-L3756) | [Red Card before recoil and recovery](regressions.md#red-card-before-recoil-and-recovery) |
| [`engine/battle/effect_commands.asm#L3859-L3881`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3859-L3881) | [Contrary at the upper Defense limit](regressions.md#contrary-at-the-upper-defense-limit), [Defense Berries behind a substitute](regressions.md#defense-berries-behind-a-substitute) |
| [`engine/battle/effect_commands.asm#L3883-L3952`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3883-L3952) | [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [`engine/battle/effect_commands.asm#L3954-L3964`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3954-L3964) | [Solar Beam in adverse weather](regressions.md#solar-beam-in-adverse-weather) |
| [`engine/battle/effect_commands.asm#L4123-L4149`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4123-L4149) | [Attack items after Transform](regressions.md#attack-items-after-transform) |
| [`engine/battle/effect_commands.asm#L4212-L4239`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4212-L4239) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations) |
| [`engine/battle/effect_commands.asm#L4293-L4315`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4293-L4315) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations) |
| [`engine/battle/effect_commands.asm#L4309-L4328`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4309-L4328) | [Solar Beam in adverse weather](regressions.md#solar-beam-in-adverse-weather) |
| [`engine/battle/effect_commands.asm#L4309-L4346`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4309-L4346) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [`engine/battle/effect_commands.asm#L4376-L4403`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4376-L4403) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`engine/battle/effect_commands.asm#L4384-L4397`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4384-L4397) | [Flash Fire after a change of ability](regressions.md#flash-fire-after-a-change-of-ability) |
| [`engine/battle/effect_commands.asm#L4426-L4437`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4426-L4437) | [Life Orb damage at the maximum roll](regressions.md#life-orb-damage-at-the-maximum-roll) |
| [`engine/battle/effect_commands.asm#L4576-L4600`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4576-L4600) | [Parental Bond after a substitute breaks](regressions.md#parental-bond-after-a-substitute-breaks) |
| [`engine/battle/effect_commands.asm#L4632-L4698`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4632-L4698) | [Reversal with more than 255 HP](regressions.md#reversal-with-more-than-255-hp) |
| [`engine/battle/effect_commands.asm#L4744-L4758`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4744-L4758) | [Survival after confusion damage](regressions.md#survival-after-confusion-damage) |
| [`engine/battle/effect_commands.asm#L4826-L4835`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4826-L4835) | [Parental Bond after a substitute breaks](regressions.md#parental-bond-after-a-substitute-breaks), [Recoil when the substitute breaks](regressions.md#recoil-when-the-substitute-breaks) |
| [`engine/battle/effect_commands.asm#L4964-L5018`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4964-L5018) | [Synchronize through a substitute](regressions.md#synchronize-through-a-substitute) |
| [`engine/battle/effect_commands.asm#L5191-L5208`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5191-L5208) | [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [`engine/battle/effect_commands.asm#L5210-L5213`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5210-L5213) | [Leech Seed](regressions.md#leech-seed) |
| [`engine/battle/effect_commands.asm#L5687-L5701`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5687-L5701) | [Eject Button after a switch move](regressions.md#eject-button-after-a-switch-move), [Red Card after a switch move](regressions.md#red-card-after-a-switch-move) |
| [`engine/battle/effect_commands.asm#L5988-L6005`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5988-L6005) | [Recoil when the substitute breaks](regressions.md#recoil-when-the-substitute-breaks) |
| [`engine/battle/effect_commands.asm#L6234-L6244`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6234-L6244) | [Sketch after Metronome](regressions.md#sketch-after-metronome) |
| [`engine/battle/effect_commands.asm#L628-L643`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L628-L643) | [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes), [Magic Bounce](regressions.md#magic-bounce), [Pressure on a move from Metronome](regressions.md#pressure-on-a-move-from-metronome) |
| [`engine/battle/effect_commands.asm#L6534-L6541`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6534-L6541) | [Protection and survival](mechanics.md#protection-and-survival) |
| [`engine/battle/effect_commands.asm#L6573-L6616`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6573-L6616) | [Flinching and the target item](regressions.md#flinching-and-the-target-item) |
| [`engine/battle/effect_commands.asm#L6575-L6616`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6575-L6616) | [Choice items and the selected move](regressions.md#choice-items-and-the-selected-move) |
| [`engine/battle/effect_commands.asm#L6596-L6613`](https://github.com/Rangi42/polishedcrystal/blob/b9f0bc5b9887bc0ff56714a2def9d98f096650fa/engine/battle/effect_commands.asm#L6596-L6613) | [Cud Chew](regressions.md#cud-chew) |
| [`engine/battle/effect_commands.asm#L733-L752`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L733-L752) | [Survival after confusion damage](regressions.md#survival-after-confusion-damage) |
| [`engine/battle/endturn.asm#L1-L74`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L1-L74) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [`engine/battle/endturn.asm#L1026-L1038`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L1026-L1038) | [Berry use after Trick](regressions.md#berry-use-after-trick) |
| [`engine/battle/endturn.asm#L1026-L1040`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L1026-L1040) | [Explosion after Unnerve ends](regressions.md#explosion-after-unnerve-ends) |
| [`engine/battle/endturn.asm#L105-L192`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L105-L192) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [`engine/battle/endturn.asm#L4-L32`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L4-L32) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [`engine/battle/endturn.asm#L532-L554`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L532-L554) | [Leech Seed](regressions.md#leech-seed) |
| [`engine/battle/endturn.asm#L65-L70`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L65-L70) | [Cud Chew with Leppa Berry](regressions.md#cud-chew-with-leppa-berry) |
| [`engine/battle/endturn.asm#L78-L192`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L78-L192) | [Knockouts and replacements](mechanics.md#knockouts-and-replacements) |
| [`engine/battle/evolve_battle.asm#L31-L36`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/evolve_battle.asm#L31-L36) | [A level on the third critical hit](regressions.md#a-level-on-the-third-critical-hit) |
| [`engine/battle/evolve_battle.asm#L38-L53`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/evolve_battle.asm#L38-L53) | [Held items after evolution](regressions.md#held-items-after-evolution) |
| [`engine/battle/evolve_battle.asm#L88-L98`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/evolve_battle.asm#L88-L98) | [A level on the third critical hit](regressions.md#a-level-on-the-third-critical-hit) |
| [`engine/battle/hidden_power.asm#L1-L12`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/hidden_power.asm#L1-L12) | [Hidden Power after Transform](regressions.md#hidden-power-after-transform) |
| [`engine/battle/hidden_power.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/hidden_power.asm) | [Hidden Power after Transform](regressions.md#hidden-power-after-transform), [Reversal and Hidden Power](mechanics.md#reversal-and-hidden-power) |
| [`engine/battle/move_effects/belly_drum.asm#L1-L16`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/belly_drum.asm#L1-L16) | [Belly Drum with Contrary](regressions.md#belly-drum-with-contrary) |
| [`engine/battle/move_effects/bug_bite.asm#L1-L31`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/bug_bite.asm#L1-L31) | [Game rules for Berries](mechanics.md#game-rules-for-berries) |
| [`engine/battle/move_effects/bug_bite.asm#L1-L43`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/bug_bite.asm#L1-L43) | [Bug Bite against a substitute](regressions.md#bug-bite-against-a-substitute) |
| [`engine/battle/move_effects/bug_bite.asm#L14-L21`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/bug_bite.asm#L14-L21) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`engine/battle/move_effects/counter.asm#L1-L25`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/counter.asm#L1-L25) | [Counter and Mirror Coat](regressions.md#counter-and-mirror-coat) |
| [`engine/battle/move_effects/curse.asm#L12-L22`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/curse.asm#L12-L22) | [Ghost Curse against a substitute](regressions.md#ghost-curse-against-a-substitute) |
| [`engine/battle/move_effects/explosion.asm#L1-L4`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/explosion.asm#L1-L4) | [Damp on the user of Explosion](regressions.md#damp-on-the-user-of-explosion) |
| [`engine/battle/move_effects/explosion.asm#L12-L35`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/explosion.asm#L12-L35) | [Explosion after Unnerve ends](regressions.md#explosion-after-unnerve-ends) |
| [`engine/battle/move_effects/explosion.asm#L22-L35`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/explosion.asm#L22-L35) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [`engine/battle/move_effects/gyro_ball.asm#L42-L65`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/gyro_ball.asm#L42-L65) | [Gyro Ball power](regressions.md#gyro-ball-power) |
| [`engine/battle/move_effects/knock_off.asm#L1-L20`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/knock_off.asm#L1-L20) | [Item loss through a substitute](regressions.md#item-loss-through-a-substitute) |
| [`engine/battle/move_effects/leech_seed.asm#L1-L26`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/leech_seed.asm#L1-L26) | [A second Leech Seed message](regressions.md#a-second-leech-seed-message) |
| [`engine/battle/move_effects/magic_bounce.asm#L57-L82`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/magic_bounce.asm#L57-L82) | [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes), [Magic Bounce](regressions.md#magic-bounce) |
| [`engine/battle/move_effects/magic_bounce.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/magic_bounce.asm) | [Magic Bounce and Spikes](regressions.md#magic-bounce-and-spikes) |
| [`engine/battle/move_effects/metronome.asm#L1-L4`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/metronome.asm#L1-L4) | [Sketch after Metronome](regressions.md#sketch-after-metronome) |
| [`engine/battle/move_effects/metronome.asm#L30-L34`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/metronome.asm#L30-L34) | [Pressure on a move from Metronome](regressions.md#pressure-on-a-move-from-metronome) |
| [`engine/battle/move_effects/metronome.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/metronome.asm) | [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [`engine/battle/move_effects/pain_split.asm#L1-L12`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/pain_split.asm#L1-L12) | [Pain Split](regressions.md#pain-split) |
| [`engine/battle/move_effects/pay_day.asm#L1-L12`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/pay_day.asm#L1-L12) | [Pay Day against a substitute](regressions.md#pay-day-against-a-substitute) |
| [`engine/battle/move_effects/rollout.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/rollout.asm) | [Magnitude and Rollout](mechanics.md#magnitude-and-rollout) |
| [`engine/battle/move_effects/sketch.asm#L22-L38`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sketch.asm#L22-L38) | [Sketch after Metronome](regressions.md#sketch-after-metronome) |
| [`engine/battle/move_effects/sketch.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sketch.asm) | [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [`engine/battle/move_effects/skill_swap.asm#L1-L26`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/skill_swap.asm#L1-L26) | [Skill Swap](regressions.md#skill-swap) |
| [`engine/battle/move_effects/sleep_talk.asm#L23-L52`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sleep_talk.asm#L23-L52) | [Sleep Talk](regressions.md#sleep-talk) |
| [`engine/battle/move_effects/sleep_talk.asm#L53-L74`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sleep_talk.asm#L53-L74) | [Sleep Talk](regressions.md#sleep-talk) |
| [`engine/battle/move_effects/thief.asm#L1-L16`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/thief.asm#L1-L16) | [Item loss through a substitute](regressions.md#item-loss-through-a-substitute) |
| [`engine/battle/move_effects/thief.asm#L16-L51`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/thief.asm#L16-L51) | [Unburden after item receipt](regressions.md#unburden-after-item-receipt) |
| [`engine/battle/move_effects/transform.asm#L1-L34`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/transform.asm#L1-L34) | [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target), [Transform and target selection](regressions.md#transform-and-target-selection) |
| [`engine/battle/move_effects/transform.asm#L76-L88`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/transform.asm#L76-L88) | [Hidden Power after Transform](regressions.md#hidden-power-after-transform) |
| [`engine/battle/move_effects/trick.asm#L23-L48`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/trick.asm#L23-L48) | [Unburden after item receipt](regressions.md#unburden-after-item-receipt) |
| [`engine/battle/move_effects/trick.asm#L40-L67`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/trick.asm#L40-L67) | [Berry use after Trick](regressions.md#berry-use-after-trick) |
| [`engine/battle/stats.asm#L49-L57`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/stats.asm#L49-L57) | [Belly Drum with Contrary](regressions.md#belly-drum-with-contrary) |
| [`engine/battle/used_move_text.asm#L22-L40`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/used_move_text.asm#L22-L40) | [Sketch after Metronome](regressions.md#sketch-after-metronome) |
| [`engine/battle_anims/pokeball_wobble.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle_anims/pokeball_wobble.asm) | [Capture rates](mechanics.md#capture-rates) |
| [`engine/events/battle_tower/battle_tower.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/events/battle_tower/battle_tower.asm) | [Battle Tower](mechanics.md#battle-tower) |
| [`engine/events/overcast.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/events/overcast.asm) | [Map weather](mechanics.md#map-weather) |
| [`engine/items/item_effects.asm#L254-L255`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/item_effects.asm#L254-L255) | [Pay Day after capture and in the Battle Tower](regressions.md#pay-day-after-capture-and-in-the-battle-tower) |
| [`engine/items/item_effects.asm#L2874-L2920`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/item_effects.asm#L2874-L2920) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [`engine/items/poke_balls.asm#L1-L8`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L1-L8) | [Maximum HP in the catch rate](regressions.md#maximum-hp-in-the-catch-rate) |
| [`engine/items/poke_balls.asm#L127-L185`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L127-L185) | [Capture rates](mechanics.md#capture-rates) |
| [`engine/items/poke_balls.asm#L223-L233`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L223-L233) | [Special wild battles](mechanics.md#special-wild-battles) |
| [`engine/items/poke_balls.asm#L296-L307`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L296-L307) | [Lure Ball in each build](mechanics.md#lure-ball-in-each-build) |
| [`engine/items/poke_balls.asm#L408-L427`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L408-L427) | [Level Ball](regressions.md#level-ball) |
| [`engine/items/poke_balls.asm#L418-L420`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L418-L420) | [Level Ball](regressions.md#level-ball) |
| [`engine/items/poke_balls.asm#L86-L111`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L86-L111) | [Maximum HP in the catch rate](regressions.md#maximum-hp-in-the-catch-rate) |
| [`engine/link/link.asm#L1121-L1250`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1121-L1250) | [Link trades](mechanics.md#link-trades) |
| [`engine/link/link.asm#L1308-L1428`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1308-L1428) | [Link trades](mechanics.md#link-trades) |
| [`engine/link/link.asm#L1429-L1687`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1429-L1687) | [Link trades](mechanics.md#link-trades) |
| [`engine/link/link.asm#L1850-L1863`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1850-L1863) | [Cable Club](mechanics.md#cable-club) |
| [`engine/link/link.asm#L2135-L2388`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L2135-L2388) | [Cable Club](mechanics.md#cable-club) |
| [`engine/link/link.asm#L226-L275`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L226-L275) | [Link battles](mechanics.md#link-battles) |
| [`engine/link/link.asm#L261-L275`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L261-L275) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/link/link.asm#L2821-L2840`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L2821-L2840) | [Cable Club](mechanics.md#cable-club) |
| [`engine/link/link.asm#L33-L113`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L33-L113) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/link/link.asm#L364-L435`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L364-L435) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/link/link.asm#L364-L471`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L364-L471) | [Link trades](mechanics.md#link-trades) |
| [`engine/link/link.asm#L437-L471`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L437-L471) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/link/link.asm#L580-L599`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L580-L599) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/link/link.asm#L748-L829`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L748-L829) | [Link trades](mechanics.md#link-trades) |
| [`engine/menus/save.asm#L227-L242`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/menus/save.asm#L227-L242) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`engine/menus/save.asm#L36-L46`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/menus/save.asm#L36-L46) | [Link trades](mechanics.md#link-trades) |
| [`engine/movie/evolution_animation.asm#L328-L347`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/movie/evolution_animation.asm#L328-L347) | [Cancel an evolution](mechanics.md#cancel-an-evolution) |
| [`engine/overworld/scripting.asm#L1260-L1292`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/overworld/scripting.asm#L1260-L1292) | [Battle results](mechanics.md#battle-results) |
| [`engine/overworld/scripting.asm#L1262-L1295`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/overworld/scripting.asm#L1262-L1295) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [`engine/pc/bills_pc.asm#L1258-L1289`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pc/bills_pc.asm#L1258-L1289) | [Trade summaries with unequal party sizes](regressions.md#trade-summaries-with-unequal-party-sizes) |
| [`engine/pc/bills_pc.asm#L1291-L1325`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pc/bills_pc.asm#L1291-L1325) | [Trade summaries with unequal party sizes](regressions.md#trade-summaries-with-unequal-party-sizes) |
| [`engine/pokemon/evolve.asm#L125-L151`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L125-L151) | [Tyrogue](mechanics.md#tyrogue) |
| [`engine/pokemon/evolve.asm#L125-L158`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L125-L158) | [Everstone and the evolution method](regressions.md#everstone-and-the-evolution-method) |
| [`engine/pokemon/evolve.asm#L153-L168`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L153-L168) | [Trade evolution](mechanics.md#trade-evolution) |
| [`engine/pokemon/evolve.asm#L192-L207`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L192-L207) | [Everstone and the evolution method](regressions.md#everstone-and-the-evolution-method) |
| [`engine/pokemon/evolve.asm#L244-L280`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L244-L280) | [Everstone and the evolution method](regressions.md#everstone-and-the-evolution-method), [Party order](mechanics.md#party-order) |
| [`engine/pokemon/evolve.asm#L296-L302`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L296-L302) | [Held items after evolution](regressions.md#held-items-after-evolution), [Trade evolution](mechanics.md#trade-evolution) |
| [`engine/pokemon/evolve.asm#L305-L351`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L305-L351) | [Everstone and the evolution method](regressions.md#everstone-and-the-evolution-method) |
| [`engine/pokemon/evolve.asm#L337-L351`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L337-L351) | [Critical hits and evolution](mechanics.md#critical-hits-and-evolution), [Farfetch'd at zero HP](regressions.md#farfetchd-at-zero-hp) |
| [`engine/pokemon/evolve.asm#L353-L362`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L353-L362) | [Everstone and the evolution method](regressions.md#everstone-and-the-evolution-method) |
| [`engine/pokemon/evolve.asm#L452-L483`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L452-L483) | [Farfetch'd at zero HP](regressions.md#farfetchd-at-zero-hp) |
| [`engine/pokemon/mon_menu.asm#L937-L953`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/mon_menu.asm#L937-L953) | [Trade summaries with unequal party sizes](regressions.md#trade-summaries-with-unequal-party-sizes) |
| [`engine/pokemon/mon_stats.asm`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/mon_stats.asm) | [Game options](mechanics.md#game-options) |
| [`engine/pokemon/move_mon.asm#L448-L512`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/move_mon.asm#L448-L512) | [Link trades](mechanics.md#link-trades) |
| [`engine/pokemon/move_mon.asm#L500-L512`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/move_mon.asm#L500-L512) | [Link trades](mechanics.md#link-trades) |
| [`engine/pokemon/move_mon.asm#L925-L950`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/move_mon.asm#L925-L950) | [Post-battle abilities](mechanics.md#post-battle-abilities) |
| [`home/battle.asm#L287-L323`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L287-L323) | [Battle results](mechanics.md#battle-results) |
| [`home/battle.asm#L292-L315`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L292-L315) | [Held items after evolution](regressions.md#held-items-after-evolution) |
| [`home/battle.asm#L324-L340`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L324-L340) | [Pickup after the turn of use](regressions.md#pickup-after-the-turn-of-use) |
| [`home/battle.asm#L553-L588`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L553-L588) | [Toxic Spikes and grounded members](regressions.md#toxic-spikes-and-grounded-members) |
| [`home/battle.asm#L695-L714`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L695-L714) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [`home/battle.asm#L809-L862`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L809-L862) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`home/math.asm#L16-L28`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/math.asm#L16-L28) | [Honey Gather at the level limits](regressions.md#honey-gather-at-the-level-limits) |
| [`home/pokemon.asm#L240-L284`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/pokemon.asm#L240-L284) | [Trainer switch choices](regressions.md#trainer-switch-choices) |
| [`home/serial.asm#L92-L142`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/serial.asm#L92-L142) | [Transfers and results](mechanics.md#transfers-and-results) |
| [`maps/MurkySwamp.asm#L193-L211`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/maps/MurkySwamp.asm#L193-L211) | [Locations](mechanics.md#locations) |
| [`maps/PokeCenter2F.asm#L77-L117`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/maps/PokeCenter2F.asm#L77-L117) | [Cable Club](mechanics.md#cable-club) |
| [`ram/wram0.asm#L312-L372`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/ram/wram0.asm#L312-L372) | [A switch changes the other side](regressions.md#a-switch-changes-the-other-side) |
| [`ram/wram0.asm#L334-L356`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/ram/wram0.asm#L334-L356) | [Baton Pass and the transferred effects](regressions.md#baton-pass-and-the-transferred-effects) |
| [`ram/wram0.asm#L358-L372`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/ram/wram0.asm#L358-L372) | [Ability records on the two consoles](regressions.md#ability-records-on-the-two-consoles) |
| [b6744ac4](https://github.com/Rangi42/polishedcrystal/commit/b6744ac49636413249c18bd546261e1b503e4f0c) | [Synchronize and Toxic Spikes](regressions.md#synchronize-and-toxic-spikes), [Toxic Spikes and grounded members](regressions.md#toxic-spikes-and-grounded-members) |
| [Bloodmoon change](https://github.com/Rangi42/polishedcrystal/commit/9b866797162391a0f8366a1a1ada2e3f0ab3e792) | [Locations](mechanics.md#locations) |
| [cc0884a9](https://github.com/Rangi42/polishedcrystal/commit/cc0884a9ead5f7fc5a8ebb0f822b78097698342a) | [Levitate at the start of a link battle](regressions.md#levitate-at-the-start-of-a-link-battle) |
| [change to the reset routine](https://github.com/Rangi42/polishedcrystal/commit/f8f0556e752fa11f42842ba6f09368f2963ff30f) | [Levitate at the start of a link battle](regressions.md#levitate-at-the-start-of-a-link-battle) |
| [changed Future Sight in 2019](https://github.com/Rangi42/polishedcrystal/commit/7232b17af22ece16e1a15e246cc802670321a08b) | [Moxie after Future Sight](regressions.md#moxie-after-future-sight) |
| [d3ee73c3](https://github.com/Rangi42/polishedcrystal/commit/d3ee73c334fb24dc7733f87a998be1ebab8b4880) | [Synchronize and Toxic Spikes](regressions.md#synchronize-and-toxic-spikes), [Toxic Spikes and grounded members](regressions.md#toxic-spikes-and-grounded-members) |
| [earlier change](https://github.com/Rangi42/polishedcrystal/commit/008f33b501c7785562061ab684fe90dd5308dfa0) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations) |
| [game 1df8af2c](https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0) | [Known difference in the reference game](mechanics.md#known-difference-in-the-reference-game), [Lure Ball in each build](mechanics.md#lure-ball-in-each-build), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target), [Separate regression tests](regressions.md#separate-regression-tests) |
| [game change](https://github.com/Rangi42/polishedcrystal/commit/56541fcd15647594b03df85b5b69afde5a025d43) | [Pay Day](mechanics.md#pay-day) |
| [game change](https://github.com/Rangi42/polishedcrystal/commit/d8e0747cd9a32d09cf0d4f099eeb37ff5ea9054e) | [Pay Day against a substitute](regressions.md#pay-day-against-a-substitute) |
| [game change 35c52628](https://github.com/Rangi42/polishedcrystal/commit/35c5262809c13f791fc3d70756c0c6cba71b0e94) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Game change 81ab797b](https://github.com/Rangi42/polishedcrystal/commit/81ab797b2666960e69c69372706384b0d0502d0b) | [Lure Ball in each build](mechanics.md#lure-ball-in-each-build) |
| [game change b9f0bc5b](https://github.com/Rangi42/polishedcrystal/commit/b9f0bc5b9887bc0ff56714a2def9d98f096650fa) | [Capture rates](mechanics.md#capture-rates) |
| [game change bab44fc2](https://github.com/Rangi42/polishedcrystal/commit/bab44fc26deb3ea9f3a16b6412f7aef59aa85a13) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [game change ffe923da](https://github.com/Rangi42/polishedcrystal/commit/ffe923dad02d080511c165179de12895c32054bc) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn) |
| [Game commit 659066bd](https://github.com/Rangi42/polishedcrystal/commit/659066bd1dd2fbd3546c08552048a5aac74e4108) | [Additional checks](cartridge-audit.md#additional-checks) |
| [Game commit a6e92229](https://github.com/Rangi42/polishedcrystal/commit/a6e92229147cc3db7c81168abb892cdac9e94ad2) | [Transform and target selection](regressions.md#transform-and-target-selection) |
| [Game commit b953d25d](https://github.com/Rangi42/polishedcrystal/commit/b953d25d1ee7be67b3933bf97168714c2a81b73f) | [Quick Powder on a copy of Ditto](regressions.md#quick-powder-on-a-copy-of-ditto) |
| [game history](https://github.com/Rangi42/polishedcrystal/commit/5cdf7914b85186c78660678fe83e45a851ba8e3b) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations) |
| [Magneton change](https://github.com/Rangi42/polishedcrystal/commit/33d589b6de076873b86f63179ad2a232f363a4f0) | [Locations](mechanics.md#locations) |
| [Polished Crystal](https://github.com/Rangi42/polishedcrystal/commit/f0dc1d1a686e40bc4a8c5bfd1b8c3721949c73f0) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Leech Seed](regressions.md#leech-seed), [Limits of the comparison](failure-audit.md#limits-of-the-comparison) |
| [Polished Crystal 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194) | [Audit of the failed battle tests](failure-audit.md#audit-of-the-failed-battle-tests), [Audit of the passing battle tests](passing-audit.md#audit-of-the-passing-battle-tests), [Check of abilities, moves and items](catalog-audit.md#check-of-abilities-moves-and-items), [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results), [Transform and Sketch](cartridge-audit.md#transform-and-sketch) |
| [PR revision](https://github.com/Rangi42/polishedcrystal/commit/84b7076c6ef7898f326efc40a53e0888aa170e38) | [Check the proposed correction](mechanics.md#check-the-proposed-correction), [Held items after evolution](regressions.md#held-items-after-evolution) |
| [Red Card and Eject Button](https://github.com/Rangi42/polishedcrystal/commit/8fe5eb238d752652cbd95bdf54981d3456e6e14e) | [Who gets credit for Future Sight](cartridge-audit.md#who-gets-credit-for-future-sight) |
| [Reversal has no random damage variation](https://github.com/Rangi42/polishedcrystal/commit/c6825f63939afebce2cecfe15c21b8d77f540b1d) | [Reversal with more than 255 HP](regressions.md#reversal-with-more-than-255-hp) |
| [Shell Bell](https://github.com/Rangi42/polishedcrystal/commit/98e864b51252ab96b18dbc7bfbd001beb35b63c3) | [Who gets credit for Future Sight](cartridge-audit.md#who-gets-credit-for-future-sight) |
| [the attacker on the bench](https://github.com/Rangi42/polishedcrystal/commit/3e28d294249a97a2ad0971a40163d4316bb87733) | [Who gets credit for Future Sight](cartridge-audit.md#who-gets-credit-for-future-sight) |

## Issues and proposed changes

| Source | Test or rule |
| --- | --- |
| [issue 1763](https://github.com/Rangi42/polishedcrystal/issues/1763) | [Magic Bounce](regressions.md#magic-bounce) |
| [Issue 1784](https://github.com/Rangi42/polishedcrystal/issues/1784) | [Held items after evolution](regressions.md#held-items-after-evolution), [Known difference in the reference game](mechanics.md#known-difference-in-the-reference-game) |
| [PR 1785](https://github.com/Rangi42/polishedcrystal/pull/1785) | [Check the proposed correction](mechanics.md#check-the-proposed-correction), [Held items after evolution](regressions.md#held-items-after-evolution) |

## Japanese Pokémon Wiki

| Source | Test or rule |
| --- | --- |
| [10まんボルト](https://wiki.pokemonwiki.com/wiki/10まんボルト) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601) | [Audit of the failed battle tests](failure-audit.md#audit-of-the-failed-battle-tests), [Audit of the passing battle tests](passing-audit.md#audit-of-the-passing-battle-tests), [Check of abilities, moves and items](catalog-audit.md#check-of-abilities-moves-and-items), [Link battles](mechanics.md#link-battles), [Link trades](mechanics.md#link-trades) |
| [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/) | [Audit of the failed battle tests](failure-audit.md#audit-of-the-failed-battle-tests), [Audit of the passing battle tests](passing-audit.md#audit-of-the-passing-battle-tests), [Check of abilities, moves and items](catalog-audit.md#check-of-abilities-moves-and-items), [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [PP](https://wiki.pokemonwiki.com/wiki/PP) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Berry effects](passing-audit.md#berry-effects), [Inventory and levels](passing-audit.md#inventory-and-levels), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Rules for the comparison](catalog-audit.md#rules-for-the-comparison), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [あおぞらメール](https://wiki.pokemonwiki.com/wiki/あおぞらメール) | [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [あかいいと](https://wiki.pokemonwiki.com/wiki/あかいいと) | [Held items D to F](catalog-audit.md#held-items-d-to-f), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [あくしゅう](https://wiki.pokemonwiki.com/wiki/あくしゅう) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [あくのはどう](https://wiki.pokemonwiki.com/wiki/あくのはどう) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [あさのひざし](https://wiki.pokemonwiki.com/wiki/あさのひざし) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [あついいわ](https://wiki.pokemonwiki.com/wiki/あついいわ) | [Held items G to I](catalog-audit.md#held-items-g-to-i), [Moves S to U](catalog-audit.md#moves-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [あついしぼう](https://wiki.pokemonwiki.com/wiki/あついしぼう) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [あつぞこブーツ](https://wiki.pokemonwiki.com/wiki/あつぞこブーツ) | [Entry hazards](mechanics.md#entry-hazards), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items G to I](catalog-audit.md#held-items-g-to-i), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves S to U](catalog-audit.md#moves-s-to-u), [Toxic Spikes and grounded members](regressions.md#toxic-spikes-and-grounded-members) |
| [あなをほる](https://wiki.pokemonwiki.com/wiki/あなをほる) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [あなをほる (状態変化)](https://wiki.pokemonwiki.com/wiki/あなをほる_%28状態変化%29) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves P to R](catalog-audit.md#moves-p-to-r), [Moves S to U](catalog-audit.md#moves-s-to-u), [Protection and survival](mechanics.md#protection-and-survival), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [あばれる](https://wiki.pokemonwiki.com/wiki/あばれる) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [あばれる (状態変化)](https://wiki.pokemonwiki.com/wiki/あばれる_%28状態変化%29) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves M to O](catalog-audit.md#moves-m-to-o), [Moves P to R](catalog-audit.md#moves-p-to-r), [Moves S to U](catalog-audit.md#moves-s-to-u), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [あまえる](https://wiki.pokemonwiki.com/wiki/あまえる) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [あまごい](https://wiki.pokemonwiki.com/wiki/あまごい) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [あまのじゃく](https://wiki.pokemonwiki.com/wiki/あまのじゃく) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Berry correction](failure-audit.md#berry-correction), [Berry effects](passing-audit.md#berry-effects), [Contrary at the upper Defense limit](regressions.md#contrary-at-the-upper-defense-limit), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [あめ](https://wiki.pokemonwiki.com/wiki/あめ) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [あめうけざら](https://wiki.pokemonwiki.com/wiki/あめうけざら) | [Abilities P to R](catalog-audit.md#abilities-p-to-r) |
| [あめふらし](https://wiki.pokemonwiki.com/wiki/あめふらし) | [Abilities D to F](catalog-audit.md#abilities-d-to-f), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [あやしいひかり](https://wiki.pokemonwiki.com/wiki/あやしいひかり) | [Moves A to C](catalog-audit.md#moves-a-to-c), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [あられ](https://wiki.pokemonwiki.com/wiki/あられ) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [あられ (天気)](https://wiki.pokemonwiki.com/wiki/あられ_%28天気%29) | [Moves G to I](catalog-audit.md#moves-g-to-i), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ありじごく](https://wiki.pokemonwiki.com/wiki/ありじごく) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [いあいぎり](https://wiki.pokemonwiki.com/wiki/いあいぎり) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [いいキズぐすり](https://wiki.pokemonwiki.com/wiki/いいキズぐすり) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Bag items S to U](catalog-audit.md#bag-items-s-to-u), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [いかく](https://wiki.pokemonwiki.com/wiki/いかく) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [いかさまダイス](https://wiki.pokemonwiki.com/wiki/いかさまダイス) | [Held items J to L](catalog-audit.md#held-items-j-to-l), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [いかり](https://wiki.pokemonwiki.com/wiki/いかり) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [いかり (状態変化)](https://wiki.pokemonwiki.com/wiki/いかり_%28状態変化%29) | [Findings by test group](failure-audit.md#findings-by-test-group), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [いかりのつぼ](https://wiki.pokemonwiki.com/wiki/いかりのつぼ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [いかりのまえば](https://wiki.pokemonwiki.com/wiki/いかりのまえば) | [Moves S to U](catalog-audit.md#moves-s-to-u), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [いかりまんじゅう](https://wiki.pokemonwiki.com/wiki/いかりまんじゅう) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [いしあたま](https://wiki.pokemonwiki.com/wiki/いしあたま) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Drain and recoil](passing-audit.md#drain-and-recoil), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves A to C](catalog-audit.md#moves-a-to-c), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves S to U](catalog-audit.md#moves-s-to-u), [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [いたずらごころ](https://wiki.pokemonwiki.com/wiki/いたずらごころ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Findings by test group](failure-audit.md#findings-by-test-group), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [いたみわけ](https://wiki.pokemonwiki.com/wiki/いたみわけ) | [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [いとをはく](https://wiki.pokemonwiki.com/wiki/いとをはく) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [いのちのたま](https://wiki.pokemonwiki.com/wiki/いのちのたま) | [Additional checks](cartridge-audit.md#additional-checks), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Held item ownership](passing-audit.md#held-item-ownership), [Held items J to L](catalog-audit.md#held-items-j-to-l), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [いばる](https://wiki.pokemonwiki.com/wiki/いばる) | [Moves S to U](catalog-audit.md#moves-s-to-u), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [いやしのすず](https://wiki.pokemonwiki.com/wiki/いやしのすず) | [Moves G to I](catalog-audit.md#moves-g-to-i), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [いやなおと](https://wiki.pokemonwiki.com/wiki/いやなおと) | [Messages and turn order](passing-audit.md#messages-and-turn-order), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [いろめがね](https://wiki.pokemonwiki.com/wiki/いろめがね) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [いわおとし](https://wiki.pokemonwiki.com/wiki/いわおとし) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [いわなだれ](https://wiki.pokemonwiki.com/wiki/いわなだれ) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [うずしお](https://wiki.pokemonwiki.com/wiki/うずしお) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [うたう](https://wiki.pokemonwiki.com/wiki/うたう) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [うるおいボディ](https://wiki.pokemonwiki.com/wiki/うるおいボディ) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [えんまく](https://wiki.pokemonwiki.com/wiki/えんまく) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [おいうち](https://wiki.pokemonwiki.com/wiki/おいうち) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Moves P to R](catalog-audit.md#moves-p-to-r), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [おいしいみず](https://wiki.pokemonwiki.com/wiki/おいしいみず) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [おうじゃのしるし](https://wiki.pokemonwiki.com/wiki/おうじゃのしるし) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Findings by test group](failure-audit.md#findings-by-test-group), [Flinching and the target item](regressions.md#flinching-and-the-target-item), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Status and action order](mechanics.md#status-and-action-order), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [おうふくビンタ](https://wiki.pokemonwiki.com/wiki/おうふくビンタ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [おおきなねっこ](https://wiki.pokemonwiki.com/wiki/おおきなねっこ) | [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [おどろかす](https://wiki.pokemonwiki.com/wiki/おどろかす) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [おにび](https://wiki.pokemonwiki.com/wiki/おにび) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [おまもりこばん](https://wiki.pokemonwiki.com/wiki/おまもりこばん) | [Held items A to C](catalog-audit.md#held-items-a-to-c), [Pay Day](mechanics.md#pay-day) |
| [おみとおし](https://wiki.pokemonwiki.com/wiki/おみとおし) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [おもさ](https://wiki.pokemonwiki.com/wiki/おもさ) | [Low Kick and weight](mechanics.md#low-kick-and-weight) |
| [おやこあい](https://wiki.pokemonwiki.com/wiki/おやこあい) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [おんがえし](https://wiki.pokemonwiki.com/wiki/おんがえし) | [Findings by test group](failure-audit.md#findings-by-test-group), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [おんぷメール](https://wiki.pokemonwiki.com/wiki/おんぷメール) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [おんみつマント](https://wiki.pokemonwiki.com/wiki/おんみつマント) | [Findings by test group](failure-audit.md#findings-by-test-group), [Held items A to C](catalog-audit.md#held-items-a-to-c), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [かいがらのすず](https://wiki.pokemonwiki.com/wiki/かいがらのすず) | [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Held item ownership](passing-audit.md#held-item-ownership), [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [かいふくのくすり](https://wiki.pokemonwiki.com/wiki/かいふくのくすり) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [かいりき](https://wiki.pokemonwiki.com/wiki/かいりき) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [かいりきバサミ](https://wiki.pokemonwiki.com/wiki/かいりきバサミ) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [かえんだま](https://wiki.pokemonwiki.com/wiki/かえんだま) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [かえんほうしゃ](https://wiki.pokemonwiki.com/wiki/かえんほうしゃ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [かがくへんかガス](https://wiki.pokemonwiki.com/wiki/かがくへんかガス) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [かげふみ](https://wiki.pokemonwiki.com/wiki/かげふみ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Wild encounters](passing-audit.md#wild-encounters) |
| [かげぶんしん](https://wiki.pokemonwiki.com/wiki/かげぶんしん) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [かぜおこし](https://wiki.pokemonwiki.com/wiki/かぜおこし) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [かぜのり](https://wiki.pokemonwiki.com/wiki/かぜのり) | [Abilities V to X](catalog-audit.md#abilities-v-to-x) |
| [かそく](https://wiki.pokemonwiki.com/wiki/かそく) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [かたいいし](https://wiki.pokemonwiki.com/wiki/かたいいし) | [Held items G to I](catalog-audit.md#held-items-g-to-i) |
| [かたいツメ](https://wiki.pokemonwiki.com/wiki/かたいツメ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [かたやぶり](https://wiki.pokemonwiki.com/wiki/かたやぶり) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Additional checks](cartridge-audit.md#additional-checks), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Held item ownership](passing-audit.md#held-item-ownership), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Low Kick and weight](mechanics.md#low-kick-and-weight), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [かちき](https://wiki.pokemonwiki.com/wiki/かちき) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [かなしばり](https://wiki.pokemonwiki.com/wiki/かなしばり) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [かなしばり (状態変化)](https://wiki.pokemonwiki.com/wiki/かなしばり_%28状態変化%29) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves D to F](catalog-audit.md#moves-d-to-f), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [かみくだく](https://wiki.pokemonwiki.com/wiki/かみくだく) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [かみつく](https://wiki.pokemonwiki.com/wiki/かみつく) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [かみなり](https://wiki.pokemonwiki.com/wiki/かみなり) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [かみなりパンチ](https://wiki.pokemonwiki.com/wiki/かみなりパンチ) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [からげんき](https://wiki.pokemonwiki.com/wiki/からげんき) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [からてチョップ](https://wiki.pokemonwiki.com/wiki/からてチョップ) | [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [からぶりほけん](https://wiki.pokemonwiki.com/wiki/からぶりほけん) | [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [からをやぶる](https://wiki.pokemonwiki.com/wiki/からをやぶる) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [かるわざ](https://wiki.pokemonwiki.com/wiki/かるわざ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Findings by test group](failure-audit.md#findings-by-test-group), [Held item ownership](passing-audit.md#held-item-ownership), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [かわらずのいし](https://wiki.pokemonwiki.com/wiki/かわらずのいし) | [Everstone](mechanics.md#everstone), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Trade evolution](mechanics.md#trade-evolution) |
| [かわらわり](https://wiki.pokemonwiki.com/wiki/かわらわり) | [Moves A to C](catalog-audit.md#moves-a-to-c), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [かわりもの](https://wiki.pokemonwiki.com/wiki/かわりもの) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [かんそうはだ](https://wiki.pokemonwiki.com/wiki/かんそうはだ) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [がくしゅうそうち](https://wiki.pokemonwiki.com/wiki/がくしゅうそうち) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Held items D to F](catalog-audit.md#held-items-d-to-f), [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [がんじょう](https://wiki.pokemonwiki.com/wiki/がんじょう) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Protection and random values](passing-audit.md#protection-and-random-values), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [きあいだま](https://wiki.pokemonwiki.com/wiki/きあいだま) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [きあいだめ](https://wiki.pokemonwiki.com/wiki/きあいだめ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [きあいのタスキ](https://wiki.pokemonwiki.com/wiki/きあいのタスキ) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Findings by test group](failure-audit.md#findings-by-test-group), [Held item ownership](passing-audit.md#held-item-ownership), [Held items D to F](catalog-audit.md#held-items-d-to-f), [Protection and random values](passing-audit.md#protection-and-random-values), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [きあいのハチマキ](https://wiki.pokemonwiki.com/wiki/きあいのハチマキ) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items D to F](catalog-audit.md#held-items-d-to-f), [Protection and random values](passing-audit.md#protection-and-random-values), [Protection and survival](mechanics.md#protection-and-survival), [Survival after confusion damage](regressions.md#survival-after-confusion-damage) |
| [きけんよち](https://wiki.pokemonwiki.com/wiki/きけんよち) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [きしかいせい](https://wiki.pokemonwiki.com/wiki/きしかいせい) | [Moves P to R](catalog-audit.md#moves-p-to-r), [Reversal and Hidden Power](mechanics.md#reversal-and-hidden-power), [Reversal with more than 255 HP](regressions.md#reversal-with-more-than-255-hp) |
| [きせきのタネ](https://wiki.pokemonwiki.com/wiki/きせきのタネ) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [きのみ](https://wiki.pokemonwiki.com/wiki/きのみ) | [Berry effects](passing-audit.md#berry-effects) |
| [きのみジュース](https://wiki.pokemonwiki.com/wiki/きのみジュース) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c), [Berry effects](passing-audit.md#berry-effects), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [きもったま](https://wiki.pokemonwiki.com/wiki/きもったま) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [きゅうけつ](https://wiki.pokemonwiki.com/wiki/きゅうけつ) | [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [きゅうしょアップ](https://wiki.pokemonwiki.com/wiki/きゅうしょアップ) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [きゅうばん](https://wiki.pokemonwiki.com/wiki/きゅうばん) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Moves P to R](catalog-audit.md#moves-p-to-r), [Protection and random values](passing-audit.md#protection-and-random-values), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [きょううん](https://wiki.pokemonwiki.com/wiki/きょううん) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage) |
| [きょうせいギプス](https://wiki.pokemonwiki.com/wiki/きょうせいギプス) | [Findings by test group](failure-audit.md#findings-by-test-group), [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [きよめのおふだ](https://wiki.pokemonwiki.com/wiki/きよめのおふだ) | [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [きりさく](https://wiki.pokemonwiki.com/wiki/きりさく) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [きれあじ](https://wiki.pokemonwiki.com/wiki/きれあじ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [きれいなぬけがら](https://wiki.pokemonwiki.com/wiki/きれいなぬけがら) | [Held items S to U](catalog-audit.md#held-items-s-to-u), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [きんちょうかん](https://wiki.pokemonwiki.com/wiki/きんちょうかん) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [ぎゃくじょう](https://wiki.pokemonwiki.com/wiki/ぎゃくじょう) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Findings by test group](failure-audit.md#findings-by-test-group), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [ぎんのこな](https://wiki.pokemonwiki.com/wiki/ぎんのこな) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [くいしんぼう](https://wiki.pokemonwiki.com/wiki/くいしんぼう) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Berry effects](passing-audit.md#berry-effects), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [くだけるよろい](https://wiki.pokemonwiki.com/wiki/くだけるよろい) | [Abilities V to X](catalog-audit.md#abilities-v-to-x), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [くろいきり](https://wiki.pokemonwiki.com/wiki/くろいきり) | [Magnitude and Rollout](mechanics.md#magnitude-and-rollout), [Moves G to I](catalog-audit.md#moves-g-to-i), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [くろいてっきゅう](https://wiki.pokemonwiki.com/wiki/くろいてっきゅう) | [Held items G to I](catalog-audit.md#held-items-g-to-i), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards) |
| [くろいまなざし](https://wiki.pokemonwiki.com/wiki/くろいまなざし) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Moves M to O](catalog-audit.md#moves-m-to-o), [Protection and random values](passing-audit.md#protection-and-random-values), [Wild encounters](passing-audit.md#wild-encounters) |
| [くろいヘドロ](https://wiki.pokemonwiki.com/wiki/くろいヘドロ) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [くろいメガネ](https://wiki.pokemonwiki.com/wiki/くろいメガネ) | [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [くろおび](https://wiki.pokemonwiki.com/wiki/くろおび) | [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [けたぐり](https://wiki.pokemonwiki.com/wiki/けたぐり) | [Abilities J to L](catalog-audit.md#abilities-j-to-l), [Low Kick and weight](mechanics.md#low-kick-and-weight), [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [けむりだま](https://wiki.pokemonwiki.com/wiki/けむりだま) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [げきりゅう](https://wiki.pokemonwiki.com/wiki/げきりゅう) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [げきりん](https://wiki.pokemonwiki.com/wiki/げきりん) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [げんきのかけら](https://wiki.pokemonwiki.com/wiki/げんきのかけら) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Rewards and party status](passing-audit.md#rewards-and-party-status) |
| [げんきのかたまり](https://wiki.pokemonwiki.com/wiki/げんきのかたまり) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o) |
| [げんしのちから](https://wiki.pokemonwiki.com/wiki/げんしのちから) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [こうかくレンズ](https://wiki.pokemonwiki.com/wiki/こうかくレンズ) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Held items V to X](catalog-audit.md#held-items-v-to-x) |
| [こうこうのしっぽ](https://wiki.pokemonwiki.com/wiki/こうこうのしっぽ) | [Findings by test group](failure-audit.md#findings-by-test-group), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [こうそくいどう](https://wiki.pokemonwiki.com/wiki/こうそくいどう) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [こうそくスピン](https://wiki.pokemonwiki.com/wiki/こうそくスピン) | [Entry hazards](mechanics.md#entry-hazards), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves J to L](catalog-audit.md#moves-j-to-l), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [こおり (状態異常)](https://wiki.pokemonwiki.com/wiki/こおり_%28状態異常%29) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [こおりなおし](https://wiki.pokemonwiki.com/wiki/こおりなおし) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i) |
| [こおりのつぶて](https://wiki.pokemonwiki.com/wiki/こおりのつぶて) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [こごえるかぜ](https://wiki.pokemonwiki.com/wiki/こごえるかぜ) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [こだわりスカーフ](https://wiki.pokemonwiki.com/wiki/こだわりスカーフ) | [Choice items and the selected move](regressions.md#choice-items-and-the-selected-move), [Held items A to C](catalog-audit.md#held-items-a-to-c), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Move selection and PP](mechanics.md#move-selection-and-pp), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [こだわりハチマキ](https://wiki.pokemonwiki.com/wiki/こだわりハチマキ) | [Held items A to C](catalog-audit.md#held-items-a-to-c), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [こだわりメガネ](https://wiki.pokemonwiki.com/wiki/こだわりメガネ) | [Held items A to C](catalog-audit.md#held-items-a-to-c), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp) |
| [こだわり系アイテム](https://wiki.pokemonwiki.com/wiki/こだわり系アイテム) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [こらえる](https://wiki.pokemonwiki.com/wiki/こらえる) | [Berry effects](passing-audit.md#berry-effects), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves D to F](catalog-audit.md#moves-d-to-f), [Protection and random values](passing-audit.md#protection-and-random-values), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [ころがる](https://wiki.pokemonwiki.com/wiki/ころがる) | [Magnitude and Rollout](mechanics.md#magnitude-and-rollout), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [こわいかお](https://wiki.pokemonwiki.com/wiki/こわいかお) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [こんじょう](https://wiki.pokemonwiki.com/wiki/こんじょう) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [こんらん](https://wiki.pokemonwiki.com/wiki/こんらん) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Findings by test group](failure-audit.md#findings-by-test-group), [Status effects and cures](passing-audit.md#status-effects-and-cures), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [ごりむちゅう](https://wiki.pokemonwiki.com/wiki/ごりむちゅう) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Findings by test group](failure-audit.md#findings-by-test-group), [Gorilla Tactics and move selection](regressions.md#gorilla-tactics-and-move-selection), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [さいせいりょく](https://wiki.pokemonwiki.com/wiki/さいせいりょく) | [Abilities P to R](catalog-audit.md#abilities-p-to-r) |
| [さいみんじゅつ](https://wiki.pokemonwiki.com/wiki/さいみんじゅつ) | [Held items V to X](catalog-audit.md#held-items-v-to-x), [Held items Y to Z](catalog-audit.md#held-items-y-to-z), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [さかさバトル](https://wiki.pokemonwiki.com/wiki/さかさバトル) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Independent table checks](passing-audit.md#independent-table-checks), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [さめはだ](https://wiki.pokemonwiki.com/wiki/さめはだ) | [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [さらさらいわ](https://wiki.pokemonwiki.com/wiki/さらさらいわ) | [Held items S to U](catalog-audit.md#held-items-s-to-u), [Moves S to U](catalog-audit.md#moves-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [しあわせタマゴ](https://wiki.pokemonwiki.com/wiki/しあわせタマゴ) | [Held items J to L](catalog-audit.md#held-items-j-to-l), [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [しぜんかいふく](https://wiki.pokemonwiki.com/wiki/しぜんかいふく) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Rewards and party status](passing-audit.md#rewards-and-party-status) |
| [したでなめる](https://wiki.pokemonwiki.com/wiki/したでなめる) | [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [しねんのずつき](https://wiki.pokemonwiki.com/wiki/しねんのずつき) | [Moves Y to Z](catalog-audit.md#moves-y-to-z) |
| [しびれごな](https://wiki.pokemonwiki.com/wiki/しびれごな) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [しめったいわ](https://wiki.pokemonwiki.com/wiki/しめったいわ) | [Held items D to F](catalog-audit.md#held-items-d-to-f), [Moves P to R](catalog-audit.md#moves-p-to-r), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [しめつけバンド](https://wiki.pokemonwiki.com/wiki/しめつけバンド) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [しめりけ](https://wiki.pokemonwiki.com/wiki/しめりけ) | [Abilities D to F](catalog-audit.md#abilities-d-to-f), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [しゅうかく](https://wiki.pokemonwiki.com/wiki/しゅうかく) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Berry effects](passing-audit.md#berry-effects) |
| [しろいきり (場の状態)](https://wiki.pokemonwiki.com/wiki/しろいきり_%28場の状態%29) | [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [しろいけむり](https://wiki.pokemonwiki.com/wiki/しろいけむり) | [Abilities V to X](catalog-audit.md#abilities-v-to-x) |
| [しろいハーブ](https://wiki.pokemonwiki.com/wiki/しろいハーブ) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Held items V to X](catalog-audit.md#held-items-v-to-x), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [しんかのきせき](https://wiki.pokemonwiki.com/wiki/しんかのきせき) | [Held items D to F](catalog-audit.md#held-items-d-to-f), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [しんがん](https://wiki.pokemonwiki.com/wiki/しんがん) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [しんそく](https://wiki.pokemonwiki.com/wiki/しんそく) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [しんぴのしずく](https://wiki.pokemonwiki.com/wiki/しんぴのしずく) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [しんぴのまもり](https://wiki.pokemonwiki.com/wiki/しんぴのまもり) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [しんぴのまもり (場の状態)](https://wiki.pokemonwiki.com/wiki/しんぴのまもり_%28場の状態%29) | [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [しんりょく](https://wiki.pokemonwiki.com/wiki/しんりょく) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [じこさいせい](https://wiki.pokemonwiki.com/wiki/じこさいせい) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [じしゃく](https://wiki.pokemonwiki.com/wiki/じしゃく) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [じしん](https://wiki.pokemonwiki.com/wiki/じしん) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [じしんかじょう](https://wiki.pokemonwiki.com/wiki/じしんかじょう) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [じならし](https://wiki.pokemonwiki.com/wiki/じならし) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [じゃくてんほけん](https://wiki.pokemonwiki.com/wiki/じゃくてんほけん) | [Held items V to X](catalog-audit.md#held-items-v-to-x) |
| [じゃれつく](https://wiki.pokemonwiki.com/wiki/じゃれつく) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [じゅうなん](https://wiki.pokemonwiki.com/wiki/じゅうなん) | [Abilities J to L](catalog-audit.md#abilities-j-to-l) |
| [じりょく](https://wiki.pokemonwiki.com/wiki/じりょく) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [じんつうりき](https://wiki.pokemonwiki.com/wiki/じんつうりき) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [すいすい](https://wiki.pokemonwiki.com/wiki/すいすい) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [すいとる](https://wiki.pokemonwiki.com/wiki/すいとる) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [すごいキズぐすり](https://wiki.pokemonwiki.com/wiki/すごいキズぐすり) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [すてみ](https://wiki.pokemonwiki.com/wiki/すてみ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [すてみタックル](https://wiki.pokemonwiki.com/wiki/すてみタックル) | [Drain and recoil](passing-audit.md#drain-and-recoil), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [すなあらし](https://wiki.pokemonwiki.com/wiki/すなあらし) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [すなあらし (天気)](https://wiki.pokemonwiki.com/wiki/すなあらし_%28天気%29) | [Moves S to U](catalog-audit.md#moves-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [すなおこし](https://wiki.pokemonwiki.com/wiki/すなおこし) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [すなかき](https://wiki.pokemonwiki.com/wiki/すなかき) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [すながくれ](https://wiki.pokemonwiki.com/wiki/すながくれ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [すなのちから](https://wiki.pokemonwiki.com/wiki/すなのちから) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [すばやさ](https://wiki.pokemonwiki.com/wiki/すばやさ) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [すりぬけ](https://wiki.pokemonwiki.com/wiki/すりぬけ) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Findings by test group](failure-audit.md#findings-by-test-group), [Held item ownership](passing-audit.md#held-item-ownership), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Switches and replacements](passing-audit.md#switches-and-replacements), [Transform and target selection](regressions.md#transform-and-target-selection) |
| [するどいくちばし](https://wiki.pokemonwiki.com/wiki/するどいくちばし) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [するどいめ](https://wiki.pokemonwiki.com/wiki/するどいめ) | [Abilities J to L](catalog-audit.md#abilities-j-to-l), [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [するどいキバ](https://wiki.pokemonwiki.com/wiki/するどいキバ) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Held items P to R](catalog-audit.md#held-items-p-to-r), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [するどいツメ](https://wiki.pokemonwiki.com/wiki/するどいツメ) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [ずつき](https://wiki.pokemonwiki.com/wiki/ずつき) | [Moves G to I](catalog-audit.md#moves-g-to-i), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [せいかく](https://wiki.pokemonwiki.com/wiki/せいかく) | [Independent table checks](passing-audit.md#independent-table-checks), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [せいぎのこころ](https://wiki.pokemonwiki.com/wiki/せいぎのこころ) | [Abilities J to L](catalog-audit.md#abilities-j-to-l) |
| [せいしんりょく](https://wiki.pokemonwiki.com/wiki/せいしんりょく) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [せいちょう](https://wiki.pokemonwiki.com/wiki/せいちょう) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [せいでんき](https://wiki.pokemonwiki.com/wiki/せいでんき) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [せいなるほのお](https://wiki.pokemonwiki.com/wiki/せいなるほのお) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [せんせいのツメ](https://wiki.pokemonwiki.com/wiki/せんせいのツメ) | [Held items P to R](catalog-audit.md#held-items-p-to-r), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Priority and Speed](mechanics.md#priority-and-speed) |
| [そうしょく](https://wiki.pokemonwiki.com/wiki/そうしょく) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [そらをとぶ](https://wiki.pokemonwiki.com/wiki/そらをとぶ) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [そらをとぶ (状態変化)](https://wiki.pokemonwiki.com/wiki/そらをとぶ_%28状態変化%29) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Moves D to F](catalog-audit.md#moves-d-to-f), [Protection and survival](mechanics.md#protection-and-survival) |
| [たいあたり](https://wiki.pokemonwiki.com/wiki/たいあたり) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [たきのぼり](https://wiki.pokemonwiki.com/wiki/たきのぼり) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [たたりめ](https://wiki.pokemonwiki.com/wiki/たたりめ) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [たつじんのおび](https://wiki.pokemonwiki.com/wiki/たつじんのおび) | [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [たべのこし](https://wiki.pokemonwiki.com/wiki/たべのこし) | [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [だいちのちから](https://wiki.pokemonwiki.com/wiki/だいちのちから) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [だいばくはつ](https://wiki.pokemonwiki.com/wiki/だいばくはつ) | [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves D to F](catalog-audit.md#moves-d-to-f), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [だいもんじ](https://wiki.pokemonwiki.com/wiki/だいもんじ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [だっしゅつパック](https://wiki.pokemonwiki.com/wiki/だっしゅつパック) | [Findings by test group](failure-audit.md#findings-by-test-group), [Held items D to F](catalog-audit.md#held-items-d-to-f), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [だっしゅつボタン](https://wiki.pokemonwiki.com/wiki/だっしゅつボタン) | [Findings by test group](failure-audit.md#findings-by-test-group), [Held items D to F](catalog-audit.md#held-items-d-to-f), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [だっぴ](https://wiki.pokemonwiki.com/wiki/だっぴ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [だましうち](https://wiki.pokemonwiki.com/wiki/だましうち) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ちいさくなる](https://wiki.pokemonwiki.com/wiki/ちいさくなる) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [ちいさくなる (状態変化)](https://wiki.pokemonwiki.com/wiki/ちいさくなる_%28状態変化%29) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [ちからずく](https://wiki.pokemonwiki.com/wiki/ちからずく) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Berry effects](passing-audit.md#berry-effects), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves D to F](catalog-audit.md#moves-d-to-f), [Pay Day and Sheer Force](cartridge-audit.md#pay-day-and-sheer-force), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [ちからのこな](https://wiki.pokemonwiki.com/wiki/ちからのこな) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [ちからのねっこ](https://wiki.pokemonwiki.com/wiki/ちからのねっこ) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [ちからのハチマキ](https://wiki.pokemonwiki.com/wiki/ちからのハチマキ) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [ちからもち](https://wiki.pokemonwiki.com/wiki/ちからもち) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [ちきゅうなげ](https://wiki.pokemonwiki.com/wiki/ちきゅうなげ) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ちくでん](https://wiki.pokemonwiki.com/wiki/ちくでん) | [Abilities V to X](catalog-audit.md#abilities-v-to-x), [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [ちどりあし](https://wiki.pokemonwiki.com/wiki/ちどりあし) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Accuracy and actions](passing-audit.md#accuracy-and-actions) |
| [ちょうおんぱ](https://wiki.pokemonwiki.com/wiki/ちょうおんぱ) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ちょすい](https://wiki.pokemonwiki.com/wiki/ちょすい) | [Abilities V to X](catalog-audit.md#abilities-v-to-x) |
| [つきのひかり](https://wiki.pokemonwiki.com/wiki/つきのひかり) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [つじぎり](https://wiki.pokemonwiki.com/wiki/つじぎり) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [つつく](https://wiki.pokemonwiki.com/wiki/つつく) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [つながりのヒモ](https://wiki.pokemonwiki.com/wiki/つながりのヒモ) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit) |
| [つのでつく](https://wiki.pokemonwiki.com/wiki/つのでつく) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [つばさでうつ](https://wiki.pokemonwiki.com/wiki/つばさでうつ) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [つばめがえし](https://wiki.pokemonwiki.com/wiki/つばめがえし) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [つめたいいわ](https://wiki.pokemonwiki.com/wiki/つめたいいわ) | [Held items G to I](catalog-audit.md#held-items-g-to-i), [Moves G to I](catalog-audit.md#moves-g-to-i), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [つめとぎ](https://wiki.pokemonwiki.com/wiki/つめとぎ) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [つららおとし](https://wiki.pokemonwiki.com/wiki/つららおとし) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [つららばり](https://wiki.pokemonwiki.com/wiki/つららばり) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [つるぎのまい](https://wiki.pokemonwiki.com/wiki/つるぎのまい) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [つるのムチ](https://wiki.pokemonwiki.com/wiki/つるのムチ) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [てきおうりょく](https://wiki.pokemonwiki.com/wiki/てきおうりょく) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [てつのこぶし](https://wiki.pokemonwiki.com/wiki/てつのこぶし) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [てつのトゲ](https://wiki.pokemonwiki.com/wiki/てつのトゲ) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [てんき](https://wiki.pokemonwiki.com/wiki/てんき) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [てんしのキッス](https://wiki.pokemonwiki.com/wiki/てんしのキッス) | [Moves S to U](catalog-audit.md#moves-s-to-u), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [てんねん](https://wiki.pokemonwiki.com/wiki/てんねん) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Accuracy and actions](passing-audit.md#accuracy-and-actions) |
| [てんのめぐみ](https://wiki.pokemonwiki.com/wiki/てんのめぐみ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [でんきだま](https://wiki.pokemonwiki.com/wiki/でんきだま) | [Attack items after Transform](regressions.md#attack-items-after-transform), [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [でんきエンジン](https://wiki.pokemonwiki.com/wiki/でんきエンジン) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [でんきショック](https://wiki.pokemonwiki.com/wiki/でんきショック) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [でんこうせっか](https://wiki.pokemonwiki.com/wiki/でんこうせっか) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [でんじは](https://wiki.pokemonwiki.com/wiki/でんじは) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [でんじほう](https://wiki.pokemonwiki.com/wiki/でんじほう) | [Moves Y to Z](catalog-audit.md#moves-y-to-z), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [とうそうしん](https://wiki.pokemonwiki.com/wiki/とうそうしん) | [Abilities P to R](catalog-audit.md#abilities-p-to-r) |
| [とくしゅわざ](https://wiki.pokemonwiki.com/wiki/とくしゅわざ) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [とくせい](https://wiki.pokemonwiki.com/wiki/とくせい) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [とけないこおり](https://wiki.pokemonwiki.com/wiki/とけないこおり) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [とっしん](https://wiki.pokemonwiki.com/wiki/とっしん) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [とつげきチョッキ](https://wiki.pokemonwiki.com/wiki/とつげきチョッキ) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Held items A to C](catalog-audit.md#held-items-a-to-c), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp) |
| [とびだすなかみ](https://wiki.pokemonwiki.com/wiki/とびだすなかみ) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [とびひざげり](https://wiki.pokemonwiki.com/wiki/とびひざげり) | [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [とんぼがえり](https://wiki.pokemonwiki.com/wiki/とんぼがえり) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Moves S to U](catalog-audit.md#moves-s-to-u), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [どく (状態異常)](https://wiki.pokemonwiki.com/wiki/どく_%28状態異常%29) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Status effects and cures](passing-audit.md#status-effects-and-cures), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [どくけし](https://wiki.pokemonwiki.com/wiki/どくけし) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c) |
| [どくしゅ](https://wiki.pokemonwiki.com/wiki/どくしゅ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Action order and status duration](passing-audit.md#action-order-and-status-duration) |
| [どくづき](https://wiki.pokemonwiki.com/wiki/どくづき) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [どくどく](https://wiki.pokemonwiki.com/wiki/どくどく) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [どくどくだま](https://wiki.pokemonwiki.com/wiki/どくどくだま) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [どくのこな](https://wiki.pokemonwiki.com/wiki/どくのこな) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [どくのトゲ](https://wiki.pokemonwiki.com/wiki/どくのトゲ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [どくばり](https://wiki.pokemonwiki.com/wiki/どくばり) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [どくびし](https://wiki.pokemonwiki.com/wiki/どくびし) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [どくびし (場の状態)](https://wiki.pokemonwiki.com/wiki/どくびし_%28場の状態%29) | [Entry hazards](mechanics.md#entry-hazards), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves S to U](catalog-audit.md#moves-s-to-u), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Toxic Spikes and grounded members](regressions.md#toxic-spikes-and-grounded-members) |
| [どくバリ](https://wiki.pokemonwiki.com/wiki/どくバリ) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [どろかけ](https://wiki.pokemonwiki.com/wiki/どろかけ) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [どろぼう](https://wiki.pokemonwiki.com/wiki/どろぼう) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Findings by test group](failure-audit.md#findings-by-test-group), [Held item ownership](passing-audit.md#held-item-ownership), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [どんかん](https://wiki.pokemonwiki.com/wiki/どんかん) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [なかよし度](https://wiki.pokemonwiki.com/wiki/なかよし度) | [Affection and survival priority](regressions.md#affection-and-survival-priority), [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Friendship and time](mechanics.md#friendship-and-time), [Protection and random values](passing-audit.md#protection-and-random-values), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [ながねぎ](https://wiki.pokemonwiki.com/wiki/ながねぎ) | [Attack items after Transform](regressions.md#attack-items-after-transform), [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [なきごえ](https://wiki.pokemonwiki.com/wiki/なきごえ) | [Findings by test group](failure-audit.md#findings-by-test-group), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [なつき度](https://wiki.pokemonwiki.com/wiki/なつき度) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Friendship and time](mechanics.md#friendship-and-time), [Inventory and levels](passing-audit.md#inventory-and-levels), [Link trades](mechanics.md#link-trades) |
| [なみのり](https://wiki.pokemonwiki.com/wiki/なみのり) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [なみのりメール](https://wiki.pokemonwiki.com/wiki/なみのりメール) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [なんでもなおし](https://wiki.pokemonwiki.com/wiki/なんでもなおし) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [にがおえメール](https://wiki.pokemonwiki.com/wiki/にがおえメール) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [にげあし](https://wiki.pokemonwiki.com/wiki/にげあし) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [にげられない](https://wiki.pokemonwiki.com/wiki/にげられない) | [Binding and escape prevention](passing-audit.md#binding-and-escape-prevention), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [にげる](https://wiki.pokemonwiki.com/wiki/にげる) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Wild encounters](passing-audit.md#wild-encounters) |
| [にどげり](https://wiki.pokemonwiki.com/wiki/にどげり) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [にほんばれ](https://wiki.pokemonwiki.com/wiki/にほんばれ) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [にほんばれ (天気)](https://wiki.pokemonwiki.com/wiki/にほんばれ_%28天気%29) | [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [にらみつける](https://wiki.pokemonwiki.com/wiki/にらみつける) | [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [ねごと](https://wiki.pokemonwiki.com/wiki/ねごと) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ねっとう](https://wiki.pokemonwiki.com/wiki/ねっとう) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ねばりのかぎづめ](https://wiki.pokemonwiki.com/wiki/ねばりのかぎづめ) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items G to I](catalog-audit.md#held-items-g-to-i) |
| [ねむけざまし](https://wiki.pokemonwiki.com/wiki/ねむけざまし) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c) |
| [ねむり](https://wiki.pokemonwiki.com/wiki/ねむり) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [ねむりごな](https://wiki.pokemonwiki.com/wiki/ねむりごな) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ねむる](https://wiki.pokemonwiki.com/wiki/ねむる) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Moves P to R](catalog-audit.md#moves-p-to-r), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ねんちゃく](https://wiki.pokemonwiki.com/wiki/ねんちゃく) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Berry effects](passing-audit.md#berry-effects), [Held item ownership](passing-audit.md#held-item-ownership), [Moves J to L](catalog-audit.md#moves-j-to-l), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ねんりき](https://wiki.pokemonwiki.com/wiki/ねんりき) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [のしかかり](https://wiki.pokemonwiki.com/wiki/のしかかり) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [のどスプレー](https://wiki.pokemonwiki.com/wiki/のどスプレー) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [のろい](https://wiki.pokemonwiki.com/wiki/のろい) | [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves A to C](catalog-audit.md#moves-a-to-c), [Protection and random values](passing-audit.md#protection-and-random-values) |
| [のろい (状態変化)](https://wiki.pokemonwiki.com/wiki/のろい_%28状態変化%29) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [のろいのおふだ](https://wiki.pokemonwiki.com/wiki/のろいのおふだ) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [のろわれボディ](https://wiki.pokemonwiki.com/wiki/のろわれボディ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [はかいこうせん](https://wiki.pokemonwiki.com/wiki/はかいこうせん) | [Findings by test group](failure-audit.md#findings-by-test-group), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves G to I](catalog-audit.md#moves-g-to-i), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [はかいのいでんし](https://wiki.pokemonwiki.com/wiki/はかいのいでんし) | [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [はがねのせいしん](https://wiki.pokemonwiki.com/wiki/はがねのせいしん) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [はがねのつばさ](https://wiki.pokemonwiki.com/wiki/はがねのつばさ) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [はたきおとす](https://wiki.pokemonwiki.com/wiki/はたきおとす) | [Berry effects](passing-audit.md#berry-effects), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Held item ownership](passing-audit.md#held-item-ownership), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [はっこう](https://wiki.pokemonwiki.com/wiki/はっこう) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [はっぱカッター](https://wiki.pokemonwiki.com/wiki/はっぱカッター) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [はとむね](https://wiki.pokemonwiki.com/wiki/はとむね) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [はどうだん](https://wiki.pokemonwiki.com/wiki/はどうだん) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [はながらメール](https://wiki.pokemonwiki.com/wiki/はながらメール) | [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [はなびらのまい](https://wiki.pokemonwiki.com/wiki/はなびらのまい) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [はねやすめ](https://wiki.pokemonwiki.com/wiki/はねやすめ) | [Drain and recoil](passing-audit.md#drain-and-recoil), [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [はねる](https://wiki.pokemonwiki.com/wiki/はねる) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [はやあし](https://wiki.pokemonwiki.com/wiki/はやあし) | [Abilities P to R](catalog-audit.md#abilities-p-to-r) |
| [はやおき](https://wiki.pokemonwiki.com/wiki/はやおき) | [Abilities D to F](catalog-audit.md#abilities-d-to-f), [Action order and status duration](passing-audit.md#action-order-and-status-duration) |
| [はらだいこ](https://wiki.pokemonwiki.com/wiki/はらだいこ) | [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [はりきり](https://wiki.pokemonwiki.com/wiki/はりきり) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Accuracy and actions](passing-audit.md#accuracy-and-actions) |
| [はんすう](https://wiki.pokemonwiki.com/wiki/はんすう) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [ばくれつパンチ](https://wiki.pokemonwiki.com/wiki/ばくれつパンチ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ばんのうごな](https://wiki.pokemonwiki.com/wiki/ばんのうごな) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i) |
| [ひかりのかべ](https://wiki.pokemonwiki.com/wiki/ひかりのかべ) | [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [ひかりのかべ (場の状態)](https://wiki.pokemonwiki.com/wiki/ひかりのかべ_%28場の状態%29) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [ひかりのこな](https://wiki.pokemonwiki.com/wiki/ひかりのこな) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [ひかりのねんど](https://wiki.pokemonwiki.com/wiki/ひかりのねんど) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Moves J to L](catalog-audit.md#moves-j-to-l), [Moves P to R](catalog-audit.md#moves-p-to-r), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [ひっかく](https://wiki.pokemonwiki.com/wiki/ひっかく) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ひっさつまえば](https://wiki.pokemonwiki.com/wiki/ひっさつまえば) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [ひでり](https://wiki.pokemonwiki.com/wiki/ひでり) | [Abilities D to F](catalog-audit.md#abilities-d-to-f), [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ひのこ](https://wiki.pokemonwiki.com/wiki/ひのこ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ひらいしん](https://wiki.pokemonwiki.com/wiki/ひらいしん) | [Abilities J to L](catalog-audit.md#abilities-j-to-l) |
| [ひるみ](https://wiki.pokemonwiki.com/wiki/ひるみ) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Findings by test group](failure-audit.md#findings-by-test-group), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ひんし](https://wiki.pokemonwiki.com/wiki/ひんし) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Rewards and party status](passing-audit.md#rewards-and-party-status), [Switches and replacements](passing-audit.md#switches-and-replacements), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint), [Wild encounters](passing-audit.md#wild-encounters) |
| [びびり](https://wiki.pokemonwiki.com/wiki/びびり) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [ふいうち](https://wiki.pokemonwiki.com/wiki/ふいうち) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ふうせん](https://wiki.pokemonwiki.com/wiki/ふうせん) | [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [Held item ownership](passing-audit.md#held-item-ownership), [Held items A to C](catalog-audit.md#held-items-a-to-c), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [ふくがん](https://wiki.pokemonwiki.com/wiki/ふくがん) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Accuracy and actions](passing-audit.md#accuracy-and-actions) |
| [ふくつのこころ](https://wiki.pokemonwiki.com/wiki/ふくつのこころ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [ふしぎなうろこ](https://wiki.pokemonwiki.com/wiki/ふしぎなうろこ) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [ふしょく](https://wiki.pokemonwiki.com/wiki/ふしょく) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [ふっかつそう](https://wiki.pokemonwiki.com/wiki/ふっかつそう) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [ふといホネ](https://wiki.pokemonwiki.com/wiki/ふといホネ) | [Attack items after Transform](regressions.md#attack-items-after-transform), [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [ふぶき](https://wiki.pokemonwiki.com/wiki/ふぶき) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [ふみつけ](https://wiki.pokemonwiki.com/wiki/ふみつけ) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ふみん](https://wiki.pokemonwiki.com/wiki/ふみん) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves) |
| [ふゆう](https://wiki.pokemonwiki.com/wiki/ふゆう) | [Abilities J to L](catalog-audit.md#abilities-j-to-l), [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Replacement effects](mechanics.md#replacement-effects) |
| [ぶつりわざ](https://wiki.pokemonwiki.com/wiki/ぶつりわざ) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [へびにらみ](https://wiki.pokemonwiki.com/wiki/へびにらみ) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [へんしん](https://wiki.pokemonwiki.com/wiki/へんしん) | [Choice items after Imposter](regressions.md#choice-items-after-imposter), [Move selection and PP](mechanics.md#move-selection-and-pp), [Moves S to U](catalog-audit.md#moves-s-to-u), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target), [Protection and random values](passing-audit.md#protection-and-random-values), [Switches and replacements](passing-audit.md#switches-and-replacements), [Transform and target selection](regressions.md#transform-and-target-selection) |
| [へんしん (状態変化)](https://wiki.pokemonwiki.com/wiki/へんしん_%28状態変化%29) | [Moves S to U](catalog-audit.md#moves-s-to-u), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [へんしんメール](https://wiki.pokemonwiki.com/wiki/へんしんメール) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [ほうし](https://wiki.pokemonwiki.com/wiki/ほうし) | [Abilities D to F](catalog-audit.md#abilities-d-to-f), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ほえる](https://wiki.pokemonwiki.com/wiki/ほえる) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves P to R](catalog-audit.md#moves-p-to-r), [Protection and random values](passing-audit.md#protection-and-random-values), [Protection and survival](mechanics.md#protection-and-survival), [Wild encounters](passing-audit.md#wild-encounters) |
| [ほのおのうず](https://wiki.pokemonwiki.com/wiki/ほのおのうず) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ほのおのからだ](https://wiki.pokemonwiki.com/wiki/ほのおのからだ) | [Abilities D to F](catalog-audit.md#abilities-d-to-f), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ほのおのパンチ](https://wiki.pokemonwiki.com/wiki/ほのおのパンチ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ほろびのうた](https://wiki.pokemonwiki.com/wiki/ほろびのうた) | [Messages and turn order](passing-audit.md#messages-and-turn-order), [Moves P to R](catalog-audit.md#moves-p-to-r), [Protection and random values](passing-audit.md#protection-and-random-values) |
| [ほろびのうた (状態変化)](https://wiki.pokemonwiki.com/wiki/ほろびのうた_%28状態変化%29) | [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [ほろびのボディ](https://wiki.pokemonwiki.com/wiki/ほろびのボディ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r) |
| [ぼうおん](https://wiki.pokemonwiki.com/wiki/ぼうおん) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Moves P to R](catalog-audit.md#moves-p-to-r), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ぼうごパット](https://wiki.pokemonwiki.com/wiki/ぼうごパット) | [Held items P to R](catalog-audit.md#held-items-p-to-r), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ぼうじん](https://wiki.pokemonwiki.com/wiki/ぼうじん) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [ぼうじんゴーグル](https://wiki.pokemonwiki.com/wiki/ぼうじんゴーグル) | [Held items S to U](catalog-audit.md#held-items-s-to-u), [Status effects and cures](passing-audit.md#status-effects-and-cures), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ぼうだん](https://wiki.pokemonwiki.com/wiki/ぼうだん) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [ぼうふう](https://wiki.pokemonwiki.com/wiki/ぼうふう) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [まがったスプーン](https://wiki.pokemonwiki.com/wiki/まがったスプーン) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [まきつく](https://wiki.pokemonwiki.com/wiki/まきつく) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [まきびし](https://wiki.pokemonwiki.com/wiki/まきびし) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [まきびし (場の状態)](https://wiki.pokemonwiki.com/wiki/まきびし_%28場の状態%29) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves S to U](catalog-audit.md#moves-s-to-u), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [まけんき](https://wiki.pokemonwiki.com/wiki/まけんき) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [まひ](https://wiki.pokemonwiki.com/wiki/まひ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Moves G to I](catalog-audit.md#moves-g-to-i), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [まひなおし](https://wiki.pokemonwiki.com/wiki/まひなおし) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [まぼろしメール](https://wiki.pokemonwiki.com/wiki/まぼろしメール) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [まもる](https://wiki.pokemonwiki.com/wiki/まもる) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [Moves P to R](catalog-audit.md#moves-p-to-r), [Protection and random values](passing-audit.md#protection-and-random-values) |
| [まもる (状態変化)](https://wiki.pokemonwiki.com/wiki/まもる_%28状態変化%29) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Berry effects](passing-audit.md#berry-effects), [Protection and random values](passing-audit.md#protection-and-random-values), [Rules for the comparison](catalog-audit.md#rules-for-the-comparison) |
| [まるくなる](https://wiki.pokemonwiki.com/wiki/まるくなる) | [Magnitude and Rollout](mechanics.md#magnitude-and-rollout), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [まるくなる (状態変化)](https://wiki.pokemonwiki.com/wiki/まるくなる_%28状態変化%29) | [Magnitude and Rollout](mechanics.md#magnitude-and-rollout), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [まんたんのくすり](https://wiki.pokemonwiki.com/wiki/まんたんのくすり) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Bag items M to O](catalog-audit.md#bag-items-m-to-o) |
| [まんまるいし](https://wiki.pokemonwiki.com/wiki/まんまるいし) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit) |
| [みがわり](https://wiki.pokemonwiki.com/wiki/みがわり) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) | [Berry effects](passing-audit.md#berry-effects), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [Held item ownership](passing-audit.md#held-item-ownership), [Moves S to U](catalog-audit.md#moves-s-to-u), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [みずいろメール](https://wiki.pokemonwiki.com/wiki/みずいろメール) | [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [みずでっぽう](https://wiki.pokemonwiki.com/wiki/みずでっぽう) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [みずのはどう](https://wiki.pokemonwiki.com/wiki/みずのはどう) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [みずのベール](https://wiki.pokemonwiki.com/wiki/みずのベール) | [Abilities V to X](catalog-audit.md#abilities-v-to-x), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn) |
| [みだれづき](https://wiki.pokemonwiki.com/wiki/みだれづき) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [みだれひっかき](https://wiki.pokemonwiki.com/wiki/みだれひっかき) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [みちづれ](https://wiki.pokemonwiki.com/wiki/みちづれ) | [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Moves D to F](catalog-audit.md#moves-d-to-f), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [みちづれ (状態変化)](https://wiki.pokemonwiki.com/wiki/みちづれ_%28状態変化%29) | [HP changes and survival](passing-audit.md#hp-changes-and-survival) |
| [みつあつめ](https://wiki.pokemonwiki.com/wiki/みつあつめ) | [Abilities G to I](catalog-audit.md#abilities-g-to-i), [Findings by test group](failure-audit.md#findings-by-test-group), [Rewards and party status](passing-audit.md#rewards-and-party-status) |
| [みねうち](https://wiki.pokemonwiki.com/wiki/みねうち) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [みやぶられている](https://wiki.pokemonwiki.com/wiki/みやぶられている) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [みやぶる](https://wiki.pokemonwiki.com/wiki/みやぶる) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [みらいにこうげき](https://wiki.pokemonwiki.com/wiki/みらいにこうげき) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [みらいよち](https://wiki.pokemonwiki.com/wiki/みらいよち) | [Moves D to F](catalog-audit.md#moves-d-to-f), [Moxie after Future Sight](regressions.md#moxie-after-future-sight), [Who gets credit for Future Sight](cartridge-audit.md#who-gets-credit-for-future-sight) |
| [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) | [Berry effects](passing-audit.md#berry-effects), [Cases that need care](catalog-audit.md#cases-that-need-care), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items G to I](catalog-audit.md#held-items-g-to-i), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Held items P to R](catalog-audit.md#held-items-p-to-r), [Held items S to U](catalog-audit.md#held-items-s-to-u), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [むしとりたいかい](https://wiki.pokemonwiki.com/wiki/むしとりたいかい) | [Capture and the contest](passing-audit.md#capture-and-the-contest) |
| [むしのさざめき](https://wiki.pokemonwiki.com/wiki/むしのさざめき) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [むしのしらせ](https://wiki.pokemonwiki.com/wiki/むしのしらせ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [めいそう](https://wiki.pokemonwiki.com/wiki/めいそう) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [めざめるパワー](https://wiki.pokemonwiki.com/wiki/めざめるパワー) | [Hidden Power after Transform](regressions.md#hidden-power-after-transform), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [めざめるパワー計算法](https://wiki.pokemonwiki.com/wiki/めざめるパワー計算法) | [Moves G to I](catalog-audit.md#moves-g-to-i), [Reversal and Hidden Power](mechanics.md#reversal-and-hidden-power) |
| [めんえき](https://wiki.pokemonwiki.com/wiki/めんえき) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [もうか](https://wiki.pokemonwiki.com/wiki/もうか) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [もうどく](https://wiki.pokemonwiki.com/wiki/もうどく) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items S to U](catalog-audit.md#held-items-s-to-u), [Moves S to U](catalog-audit.md#moves-s-to-u), [Switches and replacements](passing-audit.md#switches-and-replacements), [Wild encounters](passing-audit.md#wild-encounters) |
| [もくたん](https://wiki.pokemonwiki.com/wiki/もくたん) | [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [ものしりメガネ](https://wiki.pokemonwiki.com/wiki/ものしりメガネ) | [Held items V to X](catalog-audit.md#held-items-v-to-x) |
| [ものひろい](https://wiki.pokemonwiki.com/wiki/ものひろい) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [Rewards and party status](passing-audit.md#rewards-and-party-status) |
| [ものまねハーブ](https://wiki.pokemonwiki.com/wiki/ものまねハーブ) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [もふもふ](https://wiki.pokemonwiki.com/wiki/もふもふ) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [もらいび](https://wiki.pokemonwiki.com/wiki/もらいび) | [Abilities D to F](catalog-audit.md#abilities-d-to-f), [Flash Fire after a change of ability](regressions.md#flash-fire-after-a-change-of-ability), [Replacement effects](mechanics.md#replacement-effects) |
| [やけど](https://wiki.pokemonwiki.com/wiki/やけど) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Held items D to F](catalog-audit.md#held-items-d-to-f), [Moves V to X](catalog-audit.md#moves-v-to-x), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Status effects and cures](passing-audit.md#status-effects-and-cures), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [やけどなおし](https://wiki.pokemonwiki.com/wiki/やけどなおし) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c) |
| [やすらぎのすず](https://wiki.pokemonwiki.com/wiki/やすらぎのすず) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [やどりぎのタネ](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ) | [A second Leech Seed message](regressions.md#a-second-leech-seed-message), [Moves J to L](catalog-audit.md#moves-j-to-l) |
| [やどりぎのタネ (状態変化)](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ_%28状態変化%29) | [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves J to L](catalog-audit.md#moves-j-to-l), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [やるき](https://wiki.pokemonwiki.com/wiki/やるき) | [Abilities V to X](catalog-audit.md#abilities-v-to-x), [Action order and status duration](passing-audit.md#action-order-and-status-duration) |
| [やわらかいすな](https://wiki.pokemonwiki.com/wiki/やわらかいすな) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [ゆうばく](https://wiki.pokemonwiki.com/wiki/ゆうばく) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [ゆうれい](https://wiki.pokemonwiki.com/wiki/ゆうれい) | [Wild encounters](passing-audit.md#wild-encounters) |
| [ゆき](https://wiki.pokemonwiki.com/wiki/ゆき) | [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ゆきかき](https://wiki.pokemonwiki.com/wiki/ゆきかき) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [ゆきがくれ](https://wiki.pokemonwiki.com/wiki/ゆきがくれ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Accuracy and actions](passing-audit.md#accuracy-and-actions) |
| [ゆきなだれ](https://wiki.pokemonwiki.com/wiki/ゆきなだれ) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [ゆきふらし](https://wiki.pokemonwiki.com/wiki/ゆきふらし) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ゆびをふる](https://wiki.pokemonwiki.com/wiki/ゆびをふる) | [Moves M to O](catalog-audit.md#moves-m-to-o), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [ゆめくい](https://wiki.pokemonwiki.com/wiki/ゆめくい) | [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ゆれないおまもり](https://wiki.pokemonwiki.com/wiki/ゆれないおまもり) | [Capture and the contest](passing-audit.md#capture-and-the-contest) |
| [ようかいえき](https://wiki.pokemonwiki.com/wiki/ようかいえき) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [ようせいのハネ](https://wiki.pokemonwiki.com/wiki/ようせいのハネ) | [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [ようりょくそ](https://wiki.pokemonwiki.com/wiki/ようりょくそ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [よちむ](https://wiki.pokemonwiki.com/wiki/よちむ) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [りゅうのいかり](https://wiki.pokemonwiki.com/wiki/りゅうのいかり) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Moves D to F](catalog-audit.md#moves-d-to-f), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [りゅうのいぶき](https://wiki.pokemonwiki.com/wiki/りゅうのいぶき) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [りゅうのはどう](https://wiki.pokemonwiki.com/wiki/りゅうのはどう) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [りゅうのまい](https://wiki.pokemonwiki.com/wiki/りゅうのまい) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [りゅうのウロコ](https://wiki.pokemonwiki.com/wiki/りゅうのウロコ) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [りゅうのキバ](https://wiki.pokemonwiki.com/wiki/りゅうのキバ) | [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves A to C](catalog-audit.md#moves-a-to-c), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves G to I](catalog-audit.md#moves-g-to-i), [Moves M to O](catalog-audit.md#moves-m-to-o), [Moves Y to Z](catalog-audit.md#moves-y-to-z), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [れいとうパンチ](https://wiki.pokemonwiki.com/wiki/れいとうパンチ) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [れいとうビーム](https://wiki.pokemonwiki.com/wiki/れいとうビーム) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [わざ](https://wiki.pokemonwiki.com/wiki/わざ) | [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [わるあがき](https://wiki.pokemonwiki.com/wiki/わるあがき) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves S to U](catalog-audit.md#moves-s-to-u), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [わるいてぐせ](https://wiki.pokemonwiki.com/wiki/わるいてぐせ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Held item ownership](passing-audit.md#held-item-ownership) |
| [わるだくみ](https://wiki.pokemonwiki.com/wiki/わるだくみ) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [アイアンテール](https://wiki.pokemonwiki.com/wiki/アイアンテール) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [アイアンヘッド](https://wiki.pokemonwiki.com/wiki/アイアンヘッド) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [アイスボディ](https://wiki.pokemonwiki.com/wiki/アイスボディ) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [アクアジェット](https://wiki.pokemonwiki.com/wiki/アクアジェット) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [アクアテール](https://wiki.pokemonwiki.com/wiki/アクアテール) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [アクロバット](https://wiki.pokemonwiki.com/wiki/アクロバット) | [Move power and damage](mechanics.md#move-power-and-damage), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [アッキのみ](https://wiki.pokemonwiki.com/wiki/アッキのみ) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Berry effects](passing-audit.md#berry-effects), [Contrary at the upper Defense limit](regressions.md#contrary-at-the-upper-defense-limit), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [アナライズ](https://wiki.pokemonwiki.com/wiki/アナライズ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [アンコール](https://wiki.pokemonwiki.com/wiki/アンコール) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [アンコール (状態変化)](https://wiki.pokemonwiki.com/wiki/アンコール_%28状態変化%29) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves D to F](catalog-audit.md#moves-d-to-f), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [イバンのみ](https://wiki.pokemonwiki.com/wiki/イバンのみ) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items A to C](catalog-audit.md#held-items-a-to-c), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Priority and Speed](mechanics.md#priority-and-speed) |
| [インファイト](https://wiki.pokemonwiki.com/wiki/インファイト) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [イーブイ](https://wiki.pokemonwiki.com/wiki/イーブイ) | [Locations](mechanics.md#locations) |
| [ウソハチ](https://wiki.pokemonwiki.com/wiki/ウソハチ) | [Known moves](mechanics.md#known-moves) |
| [ウブのみ](https://wiki.pokemonwiki.com/wiki/ウブのみ) | [Held items G to I](catalog-audit.md#held-items-g-to-i) |
| [エアスラッシュ](https://wiki.pokemonwiki.com/wiki/エアスラッシュ) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [エアロブラスト](https://wiki.pokemonwiki.com/wiki/エアロブラスト) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [エナジーボール](https://wiki.pokemonwiki.com/wiki/エナジーボール) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [エフェクトガード](https://wiki.pokemonwiki.com/wiki/エフェクトガード) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i) |
| [エレキスキン](https://wiki.pokemonwiki.com/wiki/エレキスキン) | [Abilities G to I](catalog-audit.md#abilities-g-to-i) |
| [オクタンほう](https://wiki.pokemonwiki.com/wiki/オクタンほう) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [オボンのみ](https://wiki.pokemonwiki.com/wiki/オボンのみ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Bag items S to U](catalog-audit.md#bag-items-s-to-u), [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Held item ownership](passing-audit.md#held-item-ownership), [Held items S to U](catalog-audit.md#held-items-s-to-u), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Bag items A to C](catalog-audit.md#bag-items-a-to-c), [Bag items D to F](catalog-audit.md#bag-items-d-to-f), [Bag items G to I](catalog-audit.md#bag-items-g-to-i), [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Bag items M to O](catalog-audit.md#bag-items-m-to-o), [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Bag items S to U](catalog-audit.md#bag-items-s-to-u), [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items M to O](catalog-audit.md#held-items-m-to-o), [Inventory and levels](passing-audit.md#inventory-and-levels), [Moves A to C](catalog-audit.md#moves-a-to-c), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [オーロラビーム](https://wiki.pokemonwiki.com/wiki/オーロラビーム) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [カウンター](https://wiki.pokemonwiki.com/wiki/カウンター) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [カゴのみ](https://wiki.pokemonwiki.com/wiki/カゴのみ) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Bag items A to C](catalog-audit.md#bag-items-a-to-c), [Berry effects](passing-audit.md#berry-effects), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [カブトアーマー](https://wiki.pokemonwiki.com/wiki/カブトアーマー) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage) |
| [カムラのみ](https://wiki.pokemonwiki.com/wiki/カムラのみ) | [Bag items S to U](catalog-audit.md#bag-items-s-to-u), [Berry effects](passing-audit.md#berry-effects), [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [カモネギ](https://wiki.pokemonwiki.com/wiki/カモネギ) | [Critical hits and evolution](mechanics.md#critical-hits-and-evolution), [Three critical hits without a level](regressions.md#three-critical-hits-without-a-level) |
| [カーリーヘアー](https://wiki.pokemonwiki.com/wiki/カーリーヘアー) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [キズぐすり](https://wiki.pokemonwiki.com/wiki/キズぐすり) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [キノコのほうし](https://wiki.pokemonwiki.com/wiki/キノコのほうし) | [Moves S to U](catalog-audit.md#moves-s-to-u), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [キーのみ](https://wiki.pokemonwiki.com/wiki/キーのみ) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [ギガインパクト](https://wiki.pokemonwiki.com/wiki/ギガインパクト) | [Findings by test group](failure-audit.md#findings-by-test-group), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves G to I](catalog-audit.md#moves-g-to-i), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ギガドレイン](https://wiki.pokemonwiki.com/wiki/ギガドレイン) | [Drain and recoil](passing-audit.md#drain-and-recoil), [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [クイックドロウ](https://wiki.pokemonwiki.com/wiki/クイックドロウ) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [クイックボール](https://wiki.pokemonwiki.com/wiki/クイックボール) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [クラブハンマー](https://wiki.pokemonwiki.com/wiki/クラブハンマー) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [クラボのみ](https://wiki.pokemonwiki.com/wiki/クラボのみ) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c), [Berry effects](passing-audit.md#berry-effects), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [クリアチャーム](https://wiki.pokemonwiki.com/wiki/クリアチャーム) | [Held items A to C](catalog-audit.md#held-items-a-to-c), [Moves A to C](catalog-audit.md#moves-a-to-c), [Moves G to I](catalog-audit.md#moves-g-to-i), [Moves J to L](catalog-audit.md#moves-j-to-l), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [クリアボディ](https://wiki.pokemonwiki.com/wiki/クリアボディ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [クリティカット](https://wiki.pokemonwiki.com/wiki/クリティカット) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [クロスチョップ](https://wiki.pokemonwiki.com/wiki/クロスチョップ) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [ゴツゴツメット](https://wiki.pokemonwiki.com/wiki/ゴツゴツメット) | [Held item ownership](passing-audit.md#held-item-ownership), [Held items P to R](catalog-audit.md#held-items-p-to-r), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [ゴージャスボール](https://wiki.pokemonwiki.com/wiki/ゴージャスボール) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l) |
| [サイケこうせん](https://wiki.pokemonwiki.com/wiki/サイケこうせん) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [サイコキネシス](https://wiki.pokemonwiki.com/wiki/サイコキネシス) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [サイコソーダ](https://wiki.pokemonwiki.com/wiki/サイコソーダ) | [Bag items S to U](catalog-audit.md#bag-items-s-to-u) |
| [サイコブレイク](https://wiki.pokemonwiki.com/wiki/サイコブレイク) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Moves P to R](catalog-audit.md#moves-p-to-r), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [サファリゾーン](https://wiki.pokemonwiki.com/wiki/サファリゾーン) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [サファリゾーン (カントー地方)](https://wiki.pokemonwiki.com/wiki/サファリゾーン_%28カントー地方%29) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [サファリボール](https://wiki.pokemonwiki.com/wiki/サファリボール) | [Bag items S to U](catalog-audit.md#bag-items-s-to-u), [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [サンのみ](https://wiki.pokemonwiki.com/wiki/サンのみ) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Berry effects](passing-audit.md#berry-effects), [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [サンパワー](https://wiki.pokemonwiki.com/wiki/サンパワー) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ザロクのみ](https://wiki.pokemonwiki.com/wiki/ザロクのみ) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [シェルアーマー](https://wiki.pokemonwiki.com/wiki/シェルアーマー) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [シザークロス](https://wiki.pokemonwiki.com/wiki/シザークロス) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [シャドークロー](https://wiki.pokemonwiki.com/wiki/シャドークロー) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [シャドーボール](https://wiki.pokemonwiki.com/wiki/シャドーボール) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [シルクのスカーフ](https://wiki.pokemonwiki.com/wiki/シルクのスカーフ) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [シルフスコープ](https://wiki.pokemonwiki.com/wiki/シルフスコープ) | [Wild encounters](passing-audit.md#wild-encounters) |
| [シンクロ](https://wiki.pokemonwiki.com/wiki/シンクロ) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Additional checks](cartridge-audit.md#additional-checks), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Limits of the comparison](failure-audit.md#limits-of-the-comparison), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Status and action order](mechanics.md#status-and-action-order), [Synchronize and Toxic Spikes](regressions.md#synchronize-and-toxic-spikes), [Synchronize and the random check](regressions.md#synchronize-and-the-random-check) |
| [ジャイロボール](https://wiki.pokemonwiki.com/wiki/ジャイロボール) | [Gyro Ball power](regressions.md#gyro-ball-power), [Move power and damage](mechanics.md#move-power-and-damage), [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [ジャポのみ](https://wiki.pokemonwiki.com/wiki/ジャポのみ) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Berry effects](passing-audit.md#berry-effects), [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [スキルスワップ](https://wiki.pokemonwiki.com/wiki/スキルスワップ) | [Findings by test group](failure-audit.md#findings-by-test-group), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [スキルリンク](https://wiki.pokemonwiki.com/wiki/スキルリンク) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [スケッチ](https://wiki.pokemonwiki.com/wiki/スケッチ) | [Moves S to U](catalog-audit.md#moves-s-to-u), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target), [Sketch after Metronome](regressions.md#sketch-after-metronome), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [スターのみ](https://wiki.pokemonwiki.com/wiki/スターのみ) | [Bag items S to U](catalog-audit.md#bag-items-s-to-u), [Berry effects](passing-audit.md#berry-effects), [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [ストーンエッジ](https://wiki.pokemonwiki.com/wiki/ストーンエッジ) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [スナイパー](https://wiki.pokemonwiki.com/wiki/スナイパー) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [スパーク](https://wiki.pokemonwiki.com/wiki/スパーク) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [スピーダー](https://wiki.pokemonwiki.com/wiki/スピーダー) | [Bag items V to X](catalog-audit.md#bag-items-v-to-x) |
| [スピードスター](https://wiki.pokemonwiki.com/wiki/スピードスター) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [スピードパウダー](https://wiki.pokemonwiki.com/wiki/スピードパウダー) | [Held items P to R](catalog-audit.md#held-items-p-to-r), [Quick Powder on a copy of Ditto](regressions.md#quick-powder-on-a-copy-of-ditto) |
| [スピードボール](https://wiki.pokemonwiki.com/wiki/スピードボール) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [スペシャルアップ](https://wiki.pokemonwiki.com/wiki/スペシャルアップ) | [Bag items V to X](catalog-audit.md#bag-items-v-to-x) |
| [スペシャルガード](https://wiki.pokemonwiki.com/wiki/スペシャルガード) | [Bag items V to X](catalog-audit.md#bag-items-v-to-x) |
| [スーパーボール](https://wiki.pokemonwiki.com/wiki/スーパーボール) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i) |
| [ズアのみ](https://wiki.pokemonwiki.com/wiki/ズアのみ) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c), [Berry effects](passing-audit.md#berry-effects), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [ソニックブーム](https://wiki.pokemonwiki.com/wiki/ソニックブーム) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ソーラービーム](https://wiki.pokemonwiki.com/wiki/ソーラービーム) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Findings by test group](failure-audit.md#findings-by-test-group), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves S to U](catalog-audit.md#moves-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [タイプ一致ボーナス](https://wiki.pokemonwiki.com/wiki/タイプ一致ボーナス) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage) |
| [タイマーボール](https://wiki.pokemonwiki.com/wiki/タイマーボール) | [Bag items S to U](catalog-audit.md#bag-items-s-to-u), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [タネばくだん](https://wiki.pokemonwiki.com/wiki/タネばくだん) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [タポルのみ](https://wiki.pokemonwiki.com/wiki/タポルのみ) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [タマゴ](https://wiki.pokemonwiki.com/wiki/タマゴ) | [Rewards and party status](passing-audit.md#rewards-and-party-status) |
| [タマゴうみ](https://wiki.pokemonwiki.com/wiki/タマゴうみ) | [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [タマンタ](https://wiki.pokemonwiki.com/wiki/タマンタ) | [Party order](mechanics.md#party-order) |
| [タラプのみ](https://wiki.pokemonwiki.com/wiki/タラプのみ) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o), [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Berry effects](passing-audit.md#berry-effects), [Contrary at the upper Defense limit](regressions.md#contrary-at-the-upper-defense-limit), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [ターン](https://wiki.pokemonwiki.com/wiki/ターン) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Findings by test group](failure-audit.md#findings-by-test-group), [Knockouts and entry hazards](passing-audit.md#knockouts-and-entry-hazards), [Limits of the comparison](failure-audit.md#limits-of-the-comparison), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Source of the expected result](mechanics.md#source-of-the-expected-result), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ダイブボール](https://wiki.pokemonwiki.com/wiki/ダイブボール) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [ダウンロード](https://wiki.pokemonwiki.com/wiki/ダウンロード) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [ダストシュート](https://wiki.pokemonwiki.com/wiki/ダストシュート) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Cases that need care](catalog-audit.md#cases-that-need-care), [Checks of the cartridge results](cartridge-audit.md#checks-of-the-cartridge-results), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Life Orb damage at the maximum roll](regressions.md#life-orb-damage-at-the-maximum-roll), [Move power and damage](mechanics.md#move-power-and-damage), [Moves A to C](catalog-audit.md#moves-a-to-c), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves G to I](catalog-audit.md#moves-g-to-i), [Moves P to R](catalog-audit.md#moves-p-to-r), [Moves V to X](catalog-audit.md#moves-v-to-x), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ダークボール](https://wiki.pokemonwiki.com/wiki/ダークボール) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [チイラのみ](https://wiki.pokemonwiki.com/wiki/チイラのみ) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Berry effects](passing-audit.md#berry-effects), [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [チャームボイス](https://wiki.pokemonwiki.com/wiki/チャームボイス) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [チーゴのみ](https://wiki.pokemonwiki.com/wiki/チーゴのみ) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Berry effects](passing-audit.md#berry-effects), [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [テイルアーマー](https://wiki.pokemonwiki.com/wiki/テイルアーマー) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [テクスチャー](https://wiki.pokemonwiki.com/wiki/テクスチャー) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [テクニシャン](https://wiki.pokemonwiki.com/wiki/テクニシャン) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [テッポウオ](https://wiki.pokemonwiki.com/wiki/テッポウオ) | [Party order](mechanics.md#party-order) |
| [テレポート](https://wiki.pokemonwiki.com/wiki/テレポート) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Moves S to U](catalog-audit.md#moves-s-to-u), [Wild encounters](passing-audit.md#wild-encounters) |
| [ディフェンダー](https://wiki.pokemonwiki.com/wiki/ディフェンダー) | [Bag items V to X](catalog-audit.md#bag-items-v-to-x) |
| [トライアタック](https://wiki.pokemonwiki.com/wiki/トライアタック) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [トリック](https://wiki.pokemonwiki.com/wiki/トリック) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Findings by test group](failure-audit.md#findings-by-test-group), [Held item ownership](passing-audit.md#held-item-ownership), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [トリックルーム](https://wiki.pokemonwiki.com/wiki/トリックルーム) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [トリックルーム (場の状態)](https://wiki.pokemonwiki.com/wiki/トリックルーム_%28場の状態%29) | [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Moves S to U](catalog-audit.md#moves-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [トレース](https://wiki.pokemonwiki.com/wiki/トレース) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [ドわすれ](https://wiki.pokemonwiki.com/wiki/ドわすれ) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [ドラゴンクロー](https://wiki.pokemonwiki.com/wiki/ドラゴンクロー) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ドリルくちばし](https://wiki.pokemonwiki.com/wiki/ドリルくちばし) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ドリームボール](https://wiki.pokemonwiki.com/wiki/ドリームボール) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [ドレインキッス](https://wiki.pokemonwiki.com/wiki/ドレインキッス) | [Drain and recoil](passing-audit.md#drain-and-recoil), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ドレインパンチ](https://wiki.pokemonwiki.com/wiki/ドレインパンチ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ナイトヘッド](https://wiki.pokemonwiki.com/wiki/ナイトヘッド) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [ナイトメア](https://wiki.pokemonwiki.com/wiki/ナイトメア) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [ナゾのみ](https://wiki.pokemonwiki.com/wiki/ナゾのみ) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f), [Berry effects](passing-audit.md#berry-effects), [Findings by test group](failure-audit.md#findings-by-test-group), [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [ナナシのみ](https://wiki.pokemonwiki.com/wiki/ナナシのみ) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c), [Berry effects](passing-audit.md#berry-effects), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [ニトロチャージ](https://wiki.pokemonwiki.com/wiki/ニトロチャージ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ニビあられ](https://wiki.pokemonwiki.com/wiki/ニビあられ) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [ネギガナイト](https://wiki.pokemonwiki.com/wiki/ネギガナイト) | [Critical hits and evolution](mechanics.md#critical-hits-and-evolution) |
| [ネコにこばん](https://wiki.pokemonwiki.com/wiki/ネコにこばん) | [Moves P to R](catalog-audit.md#moves-p-to-r), [Pay Day after capture and in the Battle Tower](regressions.md#pay-day-after-capture-and-in-the-battle-tower), [Pay Day](mechanics.md#pay-day) |
| [ネコブのみ](https://wiki.pokemonwiki.com/wiki/ネコブのみ) | [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [ネストボール](https://wiki.pokemonwiki.com/wiki/ネストボール) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o) |
| [ネットボール](https://wiki.pokemonwiki.com/wiki/ネットボール) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o) |
| [ノーてんき](https://wiki.pokemonwiki.com/wiki/ノーてんき) | [Abilities A to C](catalog-audit.md#abilities-a-to-c), [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ノーガード](https://wiki.pokemonwiki.com/wiki/ノーガード) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Protection and survival](mechanics.md#protection-and-survival), [Transform and target selection](regressions.md#transform-and-target-selection) |
| [ハイドロポンプ](https://wiki.pokemonwiki.com/wiki/ハイドロポンプ) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [ハイパーボイス](https://wiki.pokemonwiki.com/wiki/ハイパーボイス) | [Moves G to I](catalog-audit.md#moves-g-to-i) |
| [ハイパーボール](https://wiki.pokemonwiki.com/wiki/ハイパーボール) | [Bag items S to U](catalog-audit.md#bag-items-s-to-u) |
| [ハードロック](https://wiki.pokemonwiki.com/wiki/ハードロック) | [Abilities S to U](catalog-audit.md#abilities-s-to-u) |
| [バインド](https://wiki.pokemonwiki.com/wiki/バインド) | [Binding and escape prevention](passing-audit.md#binding-and-escape-prevention), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves V to X](catalog-audit.md#moves-v-to-x), [Replacement effects](mechanics.md#replacement-effects), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [バトルタワー](https://wiki.pokemonwiki.com/wiki/バトルタワー) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [バトンタッチ](https://wiki.pokemonwiki.com/wiki/バトンタッチ) | [Binding and escape prevention](passing-audit.md#binding-and-escape-prevention), [Findings by test group](failure-audit.md#findings-by-test-group), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves A to C](catalog-audit.md#moves-a-to-c), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [バブルこうせん](https://wiki.pokemonwiki.com/wiki/バブルこうせん) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [バリアフリー](https://wiki.pokemonwiki.com/wiki/バリアフリー) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [バリアー](https://wiki.pokemonwiki.com/wiki/バリアー) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [バルキー](https://wiki.pokemonwiki.com/wiki/バルキー) | [Tyrogue](mechanics.md#tyrogue) |
| [バレットパンチ](https://wiki.pokemonwiki.com/wiki/バレットパンチ) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [パステルベール](https://wiki.pokemonwiki.com/wiki/パステルベール) | [Abilities P to R](catalog-audit.md#abilities-p-to-r) |
| [パワフルハーブ](https://wiki.pokemonwiki.com/wiki/パワフルハーブ) | [Held items P to R](catalog-audit.md#held-items-p-to-r), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves S to U](catalog-audit.md#moves-s-to-u), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [パワーアンクル](https://wiki.pokemonwiki.com/wiki/パワーアンクル) | [Held items P to R](catalog-audit.md#held-items-p-to-r), [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [パワーウィップ](https://wiki.pokemonwiki.com/wiki/パワーウィップ) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [パワーウエイト](https://wiki.pokemonwiki.com/wiki/パワーウエイト) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [パワージェム](https://wiki.pokemonwiki.com/wiki/パワージェム) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [パワーバンド](https://wiki.pokemonwiki.com/wiki/パワーバンド) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [パワーベルト](https://wiki.pokemonwiki.com/wiki/パワーベルト) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [パワーリスト](https://wiki.pokemonwiki.com/wiki/パワーリスト) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [パワーレンズ](https://wiki.pokemonwiki.com/wiki/パワーレンズ) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [パワー系アイテム](https://wiki.pokemonwiki.com/wiki/パワー系アイテム) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [パンチグローブ](https://wiki.pokemonwiki.com/wiki/パンチグローブ) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [ヒメリのみ](https://wiki.pokemonwiki.com/wiki/ヒメリのみ) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Berry effects](passing-audit.md#berry-effects), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [ヒールボール](https://wiki.pokemonwiki.com/wiki/ヒールボール) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i) |
| [ビルドアップ](https://wiki.pokemonwiki.com/wiki/ビルドアップ) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [ピチュー](https://wiki.pokemonwiki.com/wiki/ピチュー) | [Friendship and time](mechanics.md#friendship-and-time) |
| [ピッピにんぎょう](https://wiki.pokemonwiki.com/wiki/ピッピにんぎょう) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [ピヨピヨパンチ](https://wiki.pokemonwiki.com/wiki/ピヨピヨパンチ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ピントレンズ](https://wiki.pokemonwiki.com/wiki/ピントレンズ) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [ピーピーエイダー](https://wiki.pokemonwiki.com/wiki/ピーピーエイダー) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [ピーピーエイド](https://wiki.pokemonwiki.com/wiki/ピーピーエイド) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp) |
| [ピーピーマックス](https://wiki.pokemonwiki.com/wiki/ピーピーマックス) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o) |
| [ピーピーリカバー](https://wiki.pokemonwiki.com/wiki/ピーピーリカバー) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp) |
| [ファーコート](https://wiki.pokemonwiki.com/wiki/ファーコート) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [フィラのみ](https://wiki.pokemonwiki.com/wiki/フィラのみ) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f), [Berry effects](passing-audit.md#berry-effects), [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [フィルター](https://wiki.pokemonwiki.com/wiki/フィルター) | [Abilities D to F](catalog-audit.md#abilities-d-to-f) |
| [フェアリースキン](https://wiki.pokemonwiki.com/wiki/フェアリースキン) | [Abilities P to R](catalog-audit.md#abilities-p-to-r) |
| [フォーカスレンズ](https://wiki.pokemonwiki.com/wiki/フォーカスレンズ) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Held items Y to Z](catalog-audit.md#held-items-y-to-z) |
| [フシギソウ](https://wiki.pokemonwiki.com/wiki/フシギソウ) | [A level on the third critical hit](regressions.md#a-level-on-the-third-critical-hit), [Critical hits and evolution](mechanics.md#critical-hits-and-evolution) |
| [フシギダネ](https://wiki.pokemonwiki.com/wiki/フシギダネ) | [A level on the third critical hit](regressions.md#a-level-on-the-third-critical-hit), [Critical hits and evolution](mechanics.md#critical-hits-and-evolution) |
| [フラッシュ](https://wiki.pokemonwiki.com/wiki/フラッシュ) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [フレアドライブ](https://wiki.pokemonwiki.com/wiki/フレアドライブ) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [フレンドボール](https://wiki.pokemonwiki.com/wiki/フレンドボール) | [Bag items D to F](catalog-audit.md#bag-items-d-to-f) |
| [ブイブイメール](https://wiki.pokemonwiki.com/wiki/ブイブイメール) | [Held items D to F](catalog-audit.md#held-items-d-to-f) |
| [ブレイブバード](https://wiki.pokemonwiki.com/wiki/ブレイブバード) | [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [プラスパワー](https://wiki.pokemonwiki.com/wiki/プラスパワー) | [Bag items V to X](catalog-audit.md#bag-items-v-to-x) |
| [プレシャスボール](https://wiki.pokemonwiki.com/wiki/プレシャスボール) | [Bag items A to C](catalog-audit.md#bag-items-a-to-c) |
| [プレッシャー](https://wiki.pokemonwiki.com/wiki/プレッシャー) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Findings by test group](failure-audit.md#findings-by-test-group), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Pressure on a move from Metronome](regressions.md#pressure-on-a-move-from-metronome) |
| [プレミアボール](https://wiki.pokemonwiki.com/wiki/プレミアボール) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) | [Abilities J to L](catalog-audit.md#abilities-j-to-l), [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves A to C](catalog-audit.md#moves-a-to-c), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves G to I](catalog-audit.md#moves-g-to-i), [Moves J to L](catalog-audit.md#moves-j-to-l), [Moves M to O](catalog-audit.md#moves-m-to-o), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [ヘドロばくだん](https://wiki.pokemonwiki.com/wiki/ヘドロばくだん) | [Moves S to U](catalog-audit.md#moves-s-to-u) |
| [ヘビーボール](https://wiki.pokemonwiki.com/wiki/ヘビーボール) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i) |
| [ベノムショック](https://wiki.pokemonwiki.com/wiki/ベノムショック) | [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [ベロリンガ](https://wiki.pokemonwiki.com/wiki/ベロリンガ) | [Known moves](mechanics.md#known-moves) |
| [ホネブーメラン](https://wiki.pokemonwiki.com/wiki/ホネブーメラン) | [Moves A to C](catalog-audit.md#moves-a-to-c) |
| [ボルトチェンジ](https://wiki.pokemonwiki.com/wiki/ボルトチェンジ) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Moves V to X](catalog-audit.md#moves-v-to-x), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [ポイズンヒール](https://wiki.pokemonwiki.com/wiki/ポイズンヒール) | [Abilities P to R](catalog-audit.md#abilities-p-to-r), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn) |
| [ポイントアップ](https://wiki.pokemonwiki.com/wiki/ポイントアップ) | [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp) |
| [ポケモンずかん](https://wiki.pokemonwiki.com/wiki/ポケモンずかん) | [Capture and the contest](passing-audit.md#capture-and-the-contest) |
| [ポケモンチェンジ](https://wiki.pokemonwiki.com/wiki/ポケモンチェンジ) | [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [ポケモン預かりシステム](https://wiki.pokemonwiki.com/wiki/ポケモン預かりシステム) | [Capture and the contest](passing-audit.md#capture-and-the-contest) |
| [マイペース](https://wiki.pokemonwiki.com/wiki/マイペース) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Held items A to C](catalog-audit.md#held-items-a-to-c), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves A to C](catalog-audit.md#moves-a-to-c), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [マグニチュード](https://wiki.pokemonwiki.com/wiki/マグニチュード) | [Magnitude and Rollout](mechanics.md#magnitude-and-rollout), [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [マグマのよろい](https://wiki.pokemonwiki.com/wiki/マグマのよろい) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [マジカルシャイン](https://wiki.pokemonwiki.com/wiki/マジカルシャイン) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Berry effects](passing-audit.md#berry-effects), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Drain and recoil](passing-audit.md#drain-and-recoil), [Findings by test group](failure-audit.md#findings-by-test-group), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Protection and random values](passing-audit.md#protection-and-random-values), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [マジックコート (状態変化)](https://wiki.pokemonwiki.com/wiki/マジックコート_%28状態変化%29) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [マジックミラー](https://wiki.pokemonwiki.com/wiki/マジックミラー) | [Abilities M to O](catalog-audit.md#abilities-m-to-o), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [マスターボール](https://wiki.pokemonwiki.com/wiki/マスターボール) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o), [Capture and the contest](passing-audit.md#capture-and-the-contest), [Wild encounters](passing-audit.md#wild-encounters) |
| [マッハパンチ](https://wiki.pokemonwiki.com/wiki/マッハパンチ) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [マトマのみ](https://wiki.pokemonwiki.com/wiki/マトマのみ) | [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [マルチスケイル](https://wiki.pokemonwiki.com/wiki/マルチスケイル) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [ミサイルばり](https://wiki.pokemonwiki.com/wiki/ミサイルばり) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [ミックスオレ](https://wiki.pokemonwiki.com/wiki/ミックスオレ) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l) |
| [ミュウツー](https://wiki.pokemonwiki.com/wiki/ミュウツー) | [Findings by test group](failure-audit.md#findings-by-test-group), [Held items A to C](catalog-audit.md#held-items-a-to-c) |
| [ミラクルスキン](https://wiki.pokemonwiki.com/wiki/ミラクルスキン) | [Abilities V to X](catalog-audit.md#abilities-v-to-x), [Accuracy and actions](passing-audit.md#accuracy-and-actions) |
| [ミラーコート](https://wiki.pokemonwiki.com/wiki/ミラーコート) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Findings by test group](failure-audit.md#findings-by-test-group), [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [ミルクのみ](https://wiki.pokemonwiki.com/wiki/ミルクのみ) | [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ムラっけ](https://wiki.pokemonwiki.com/wiki/ムラっけ) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [ムーンフォース](https://wiki.pokemonwiki.com/wiki/ムーンフォース) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [ムーンボール](https://wiki.pokemonwiki.com/wiki/ムーンボール) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o) |
| [メガドレイン](https://wiki.pokemonwiki.com/wiki/メガドレイン) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [メガホーン](https://wiki.pokemonwiki.com/wiki/メガホーン) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [メガランチャー](https://wiki.pokemonwiki.com/wiki/メガランチャー) | [Abilities M to O](catalog-audit.md#abilities-m-to-o) |
| [メタルクロー](https://wiki.pokemonwiki.com/wiki/メタルクロー) | [Moves M to O](catalog-audit.md#moves-m-to-o) |
| [メタルコート](https://wiki.pokemonwiki.com/wiki/メタルコート) | [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Held items M to O](catalog-audit.md#held-items-m-to-o), [Trade evolution](mechanics.md#trade-evolution) |
| [メタルパウダー](https://wiki.pokemonwiki.com/wiki/メタルパウダー) | [Held items M to O](catalog-audit.md#held-items-m-to-o), [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [メトロノーム](https://wiki.pokemonwiki.com/wiki/メトロノーム) | [Held items M to O](catalog-audit.md#held-items-m-to-o) |
| [メロメロ](https://wiki.pokemonwiki.com/wiki/メロメロ) | [Moves A to C](catalog-audit.md#moves-a-to-c), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [メロメロ (状態変化)](https://wiki.pokemonwiki.com/wiki/メロメロ_%28状態変化%29) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [メロメロボディ](https://wiki.pokemonwiki.com/wiki/メロメロボディ) | [Abilities A to C](catalog-audit.md#abilities-a-to-c) |
| [メンタルハーブ](https://wiki.pokemonwiki.com/wiki/メンタルハーブ) | [Held items M to O](catalog-audit.md#held-items-m-to-o), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Moves D to F](catalog-audit.md#moves-d-to-f), [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [メール](https://wiki.pokemonwiki.com/wiki/メール) | [Cable Club](mechanics.md#cable-club), [Held items A to C](catalog-audit.md#held-items-a-to-c), [Held items D to F](catalog-audit.md#held-items-d-to-f), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Held items M to O](catalog-audit.md#held-items-m-to-o), [Held items P to R](catalog-audit.md#held-items-p-to-r), [Held items S to U](catalog-audit.md#held-items-s-to-u) |
| [モモンのみ](https://wiki.pokemonwiki.com/wiki/モモンのみ) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Berry effects](passing-audit.md#berry-effects), [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [モンスターボール](https://wiki.pokemonwiki.com/wiki/モンスターボール) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [モンスターボール (総称)](https://wiki.pokemonwiki.com/wiki/モンスターボール_%28総称%29) | [Capture and the contest](passing-audit.md#capture-and-the-contest) |
| [モーモーミルク](https://wiki.pokemonwiki.com/wiki/モーモーミルク) | [Bag items M to O](catalog-audit.md#bag-items-m-to-o) |
| [ヤタピのみ](https://wiki.pokemonwiki.com/wiki/ヤタピのみ) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Berry effects](passing-audit.md#berry-effects), [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [ヨクアタール](https://wiki.pokemonwiki.com/wiki/ヨクアタール) | [Bag items V to X](catalog-audit.md#bag-items-v-to-x) |
| [ライトメタル](https://wiki.pokemonwiki.com/wiki/ライトメタル) | [Abilities J to L](catalog-audit.md#abilities-j-to-l), [Low Kick and weight](mechanics.md#low-kick-and-weight) |
| [ラスターカノン](https://wiki.pokemonwiki.com/wiki/ラスターカノン) | [Moves D to F](catalog-audit.md#moves-d-to-f) |
| [ラッキーパンチ](https://wiki.pokemonwiki.com/wiki/ラッキーパンチ) | [Attack items after Transform](regressions.md#attack-items-after-transform), [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [ラブラブボール](https://wiki.pokemonwiki.com/wiki/ラブラブボール) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [ラブリーメール](https://wiki.pokemonwiki.com/wiki/ラブリーメール) | [Held items J to L](catalog-audit.md#held-items-j-to-l) |
| [ラムのみ](https://wiki.pokemonwiki.com/wiki/ラムのみ) | [Action order and status duration](passing-audit.md#action-order-and-status-duration), [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Berry effects](passing-audit.md#berry-effects), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [ランク補正](https://wiki.pokemonwiki.com/wiki/ランク補正) | [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [Moves A to C](catalog-audit.md#moves-a-to-c), [Moves S to U](catalog-audit.md#moves-s-to-u), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [リピートボール](https://wiki.pokemonwiki.com/wiki/リピートボール) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r) |
| [リフレクター](https://wiki.pokemonwiki.com/wiki/リフレクター) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [リフレクター (場の状態)](https://wiki.pokemonwiki.com/wiki/リフレクター_%28場の状態%29) | [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Diagnostics and the end of a turn](passing-audit.md#diagnostics-and-the-end-of-a-turn), [Screens and stat stages](passing-audit.md#screens-and-stat-stages), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [リュガのみ](https://wiki.pokemonwiki.com/wiki/リュガのみ) | [Bag items G to I](catalog-audit.md#bag-items-g-to-i), [Berry effects](passing-audit.md#berry-effects), [Held items G to I](catalog-audit.md#held-items-g-to-i) |
| [リーフガード](https://wiki.pokemonwiki.com/wiki/リーフガード) | [Abilities J to L](catalog-audit.md#abilities-j-to-l), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [ルアーボール](https://wiki.pokemonwiki.com/wiki/ルアーボール) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Findings by test group](failure-audit.md#findings-by-test-group), [Lure Ball in each build](mechanics.md#lure-ball-in-each-build) |
| [ルームサービス](https://wiki.pokemonwiki.com/wiki/ルームサービス) | [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [レッドカード](https://wiki.pokemonwiki.com/wiki/レッドカード) | [Findings by test group](failure-audit.md#findings-by-test-group), [Held items P to R](catalog-audit.md#held-items-p-to-r), [Switches and replacements](passing-audit.md#switches-and-replacements), [Transform and Sketch](cartridge-audit.md#transform-and-sketch) |
| [レベル](https://wiki.pokemonwiki.com/wiki/レベル) | [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [レベルボール](https://wiki.pokemonwiki.com/wiki/レベルボール) | [Bag items J to L](catalog-audit.md#bag-items-j-to-l), [Capture rates](mechanics.md#capture-rates), [Findings by test group](failure-audit.md#findings-by-test-group), [Level Ball](regressions.md#level-ball) |
| [レンブのみ](https://wiki.pokemonwiki.com/wiki/レンブのみ) | [Bag items P to R](catalog-audit.md#bag-items-p-to-r), [Berry effects](passing-audit.md#berry-effects), [Held items P to R](catalog-audit.md#held-items-p-to-r) |
| [ロックブラスト](https://wiki.pokemonwiki.com/wiki/ロックブラスト) | [Moves P to R](catalog-audit.md#moves-p-to-r) |
| [ロメのみ](https://wiki.pokemonwiki.com/wiki/ロメのみ) | [Held items G to I](catalog-audit.md#held-items-g-to-i) |
| [ワイルドボルト](https://wiki.pokemonwiki.com/wiki/ワイルドボルト) | [Drain and recoil](passing-audit.md#drain-and-recoil), [Moves V to X](catalog-audit.md#moves-v-to-x) |
| [個体値](https://wiki.pokemonwiki.com/wiki/個体値) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone) |
| [優先度](https://wiki.pokemonwiki.com/wiki/優先度) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Messages and turn order](passing-audit.md#messages-and-turn-order) |
| [努力値](https://wiki.pokemonwiki.com/wiki/努力値) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [反動技](https://wiki.pokemonwiki.com/wiki/反動技) | [Drain and recoil](passing-audit.md#drain-and-recoil), [HP and stat calculations](passing-audit.md#hp-and-stat-calculations), [HP changes and survival](passing-audit.md#hp-changes-and-survival), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves S to U](catalog-audit.md#moves-s-to-u), [Moves V to X](catalog-audit.md#moves-v-to-x), [When both final Pokémon faint](mechanics.md#when-both-final-pokémon-faint) |
| [命中](https://wiki.pokemonwiki.com/wiki/命中) | [Accuracy and actions](passing-audit.md#accuracy-and-actions), [Screens and stat stages](passing-audit.md#screens-and-stat-stages) |
| [徘徊系ポケモン](https://wiki.pokemonwiki.com/wiki/徘徊系ポケモン) | [Wild encounters](passing-audit.md#wild-encounters) |
| [急所](https://wiki.pokemonwiki.com/wiki/急所) | [Abilities S to U](catalog-audit.md#abilities-s-to-u), [Counterattacks and damage](passing-audit.md#counterattacks-and-damage), [Held items J to L](catalog-audit.md#held-items-j-to-l), [Held items P to R](catalog-audit.md#held-items-p-to-r), [Held items S to U](catalog-audit.md#held-items-s-to-u), [Moves A to C](catalog-audit.md#moves-a-to-c), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves J to L](catalog-audit.md#moves-j-to-l), [Moves M to O](catalog-audit.md#moves-m-to-o), [Moves P to R](catalog-audit.md#moves-p-to-r), [Moves S to U](catalog-audit.md#moves-s-to-u), [Moves V to X](catalog-audit.md#moves-v-to-x), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity) |
| [捕獲処理](https://wiki.pokemonwiki.com/wiki/捕獲処理) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Capture and the contest](passing-audit.md#capture-and-the-contest), [Findings by test group](failure-audit.md#findings-by-test-group), [Rules for the comparison](catalog-audit.md#rules-for-the-comparison) |
| [状態異常](https://wiki.pokemonwiki.com/wiki/状態異常) | [Status effects and cures](passing-audit.md#status-effects-and-cures) |
| [相性](https://wiki.pokemonwiki.com/wiki/相性) | [Automatic choices and reserves](passing-audit.md#automatic-choices-and-reserves), [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Findings by test group](failure-audit.md#findings-by-test-group), [Independent table checks](passing-audit.md#independent-table-checks), [Messages and turn order](passing-audit.md#messages-and-turn-order), [Moves D to F](catalog-audit.md#moves-d-to-f), [Moves M to O](catalog-audit.md#moves-m-to-o), [Moves P to R](catalog-audit.md#moves-p-to-r), [Moves S to U](catalog-audit.md#moves-s-to-u), [Moves V to X](catalog-audit.md#moves-v-to-x), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Rules for the comparison](catalog-audit.md#rules-for-the-comparison), [Switches and replacements](passing-audit.md#switches-and-replacements), [Type chart and weather](passing-audit.md#type-chart-and-weather) |
| [経験値](https://wiki.pokemonwiki.com/wiki/経験値) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Inventory and levels](passing-audit.md#inventory-and-levels) |
| [通信ケーブル](https://wiki.pokemonwiki.com/wiki/通信ケーブル) | [Link battles](mechanics.md#link-battles) |
| [通信交換](https://wiki.pokemonwiki.com/wiki/通信交換) | [Link trades](mechanics.md#link-trades) |
| [通信対戦](https://wiki.pokemonwiki.com/wiki/通信対戦) | [Link battles](mechanics.md#link-battles) |
| [連続攻撃技](https://wiki.pokemonwiki.com/wiki/連続攻撃技) | [Findings by test group](failure-audit.md#findings-by-test-group), [Move restrictions and PP](passing-audit.md#move-restrictions-and-pp), [Repeated hits and immunity](passing-audit.md#repeated-hits-and-immunity), [Switches and replacements](passing-audit.md#switches-and-replacements) |
| [進化](https://wiki.pokemonwiki.com/wiki/進化) | [Battle options and the Safari Zone](passing-audit.md#battle-options-and-the-safari-zone), [Evolution and battle exit](passing-audit.md#evolution-and-battle-exit), [Findings by test group](failure-audit.md#findings-by-test-group), [Known moves](mechanics.md#known-moves) |
| [進化キャンセル](https://wiki.pokemonwiki.com/wiki/進化キャンセル) | [Cancel an evolution](mechanics.md#cancel-an-evolution) |

## Other references

| Source | Test or rule |
| --- | --- |
| [`docs/regressions.md#a-trap-after-the-opponent-leaves`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#a-trap-after-the-opponent-leaves) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#bad-poison-after-baton-pass`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#bad-poison-after-baton-pass) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#binding-after-the-target-uses-baton-pass`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#binding-after-the-target-uses-baton-pass) | [Changes to the tests](passing-audit.md#changes-to-the-tests) |
| [`docs/regressions.md#binding-moves-against-a-substitute`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#binding-moves-against-a-substitute) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#brave-bird`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#brave-bird) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#choice-items-from-trick`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#choice-items-from-trick) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#choice-lock-before-the-first-move`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#choice-lock-before-the-first-move) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#critical-capture-at-the-rate-limit`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#critical-capture-at-the-rate-limit) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#custap-berry-before-a-move`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#custap-berry-before-a-move) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#damage-on-the-last-turn-of-a-trap`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#damage-on-the-last-turn-of-a-trap) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#dusk-ball`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#dusk-ball) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#flinches-after-a-substitute-breaks`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#flinches-after-a-substitute-breaks) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#flinches-with-covert-cloak`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#flinches-with-covert-cloak) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#freeze-in-sunlight`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#freeze-in-sunlight) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#heavy-boots-and-toxic-spikes`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#heavy-boots-and-toxic-spikes) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#held-items-during-two-switches`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#held-items-during-two-switches) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#infiltrator-against-mist`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#infiltrator-against-mist) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#innards-out`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#innards-out) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#level-ball`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#level-ball) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#love-ball`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#love-ball) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#lower-evasion-and-accuracy-abilities`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#lower-evasion-and-accuracy-abilities) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#lure-ball`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#lure-ball) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#magic-guard-against-liquid-ooze`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#magic-guard-against-liquid-ooze) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#magic-guard-and-bad-poison`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#magic-guard-and-bad-poison) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#magic-guard-and-black-sludge`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#magic-guard-and-black-sludge) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#magic-guard-and-trap-duration`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#magic-guard-and-trap-duration) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#move-history-after-baton-pass`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#move-history-after-baton-pass) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#prankster-and-soundproof`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#prankster-and-soundproof) | [Findings by test group](failure-audit.md#findings-by-test-group), [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [`docs/regressions.md#protection-against-poison-touch`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#protection-against-poison-touch) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#rage-before-the-next-action`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#rage-before-the-next-action) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#recharge-after-a-late-hit`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#recharge-after-a-late-hit) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#reckless-with-flare-blitz`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#reckless-with-flare-blitz) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#return`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#return) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#roar-and-protect`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#roar-and-protect) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#sheer-force-and-rapid-spin`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#sheer-force-and-rapid-spin) | [Findings by test group](failure-audit.md#findings-by-test-group), [Limits of the evidence](cartridge-audit.md#limits-of-the-evidence) |
| [`docs/regressions.md#speed-with-effort-value-items`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#speed-with-effort-value-items) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#struggle-recoil`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#struggle-recoil) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#sturdy-and-focus-items`](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#sturdy-and-focus-items) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#switch-items-and-a-substitute`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#switch-items-and-a-substitute) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#synchronize-with-a-held-orb`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#synchronize-with-a-held-orb) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#timer-ball`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#timer-ball) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#trainer-potions`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#trainer-potions) | [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md#weak-armor`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#weak-armor) | [Evidence for failed checks](cartridge-audit.md#evidence-for-failed-checks), [Findings by test group](failure-audit.md#findings-by-test-group) |
| [`docs/regressions.md`](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md) | [Separate regression tests](regressions.md#separate-regression-tests) |
| [`engine/battle/core.asm#L3590-L3648`](https://github.com/pret/pokecrystal/blob/master/engine/battle/core.asm#L3590-L3648) | [Special wild battles](mechanics.md#special-wild-battles) |
| [`engine/battle/move_effects/baton_pass.asm#L154-L162`](https://github.com/pret/pokecrystal/blob/cd787f948bdf0d9b3ecf63912e98511fe5c96d66/engine/battle/move_effects/baton_pass.asm#L154-L162) | [Binding and escape prevention](passing-audit.md#binding-and-escape-prevention) |
| [`include/constants/battle.h#L140-L141`](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/include/constants/battle.h#L140-L141) | [Binding and escape prevention](passing-audit.md#binding-and-escape-prevention) |
| [`src/battle_main.c#L3173-L3176`](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_main.c#L3173-L3176) | [Binding and escape prevention](passing-audit.md#binding-and-escape-prevention) |
| [`src/party.c#L128-L138`](https://github.com/pret/pokeplatinum/blob/458f65910f3e7a7dc0b3aca3b28c2086ca1b5b96/src/party.c#L128-L138) | [Party order](mechanics.md#party-order) |
| [`src/pokemon.c#L3676-L3682`](https://github.com/pret/pokeplatinum/blob/458f65910f3e7a7dc0b3aca3b28c2086ca1b5b96/src/pokemon.c#L3676-L3682) | [Party order](mechanics.md#party-order) |
| [`src/pokemon.c#L811-L829`](https://github.com/pret/pokeplatinum/blob/458f65910f3e7a7dc0b3aca3b28c2086ca1b5b96/src/pokemon.c#L811-L829) | [Party order](mechanics.md#party-order) |
| [github.com – Crystal](https://github.com/pret/pokecrystal) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [github.com – Emerald](https://github.com/pret/pokeemerald) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [github.com – Platinum](https://github.com/pret/pokeplatinum) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [www.dragonflycave.com – The Cave of Dragonflies](https://www.dragonflycave.com/mechanics/gen-vi-vii-capturing) | [Capture rates](mechanics.md#capture-rates), [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [www.psypokes.com – Psypoke](https://www.psypokes.com/dex/techdex/035) | [Effects at the end of the turn](mechanics.md#effects-at-the-end-of-the-turn), [Source of the expected result](mechanics.md#source-of-the-expected-result) |

## Pokémon Database

| Source | Test or rule |
| --- | --- |
| [Agility](https://pokemondb.net/move/agility) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Air Balloon](https://pokemondb.net/item/air-balloon) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Amulet Coin](https://pokemondb.net/item/amulet-coin) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Antidote](https://pokemondb.net/item/antidote) | [Bag items](mechanics.md#bag-items) |
| [Assault Vest](https://pokemondb.net/item/assault-vest) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Baton Pass](https://pokemondb.net/move/baton-pass) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Calm Mind](https://pokemondb.net/move/calm-mind) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Chlorophyll](https://pokemondb.net/ability/chlorophyll) | [Ability controls](mechanics.md#ability-controls) |
| [Clear Body](https://pokemondb.net/ability/clear-body) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Contrary](https://pokemondb.net/ability/contrary) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Counter](https://pokemondb.net/move/counter) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Cud Chew](https://pokemondb.net/ability/cud-chew) | [Cud Chew](regressions.md#cud-chew) |
| [Damp](https://pokemondb.net/ability/damp) | [Damp on the user of Explosion](regressions.md#damp-on-the-user-of-explosion), [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Dig](https://pokemondb.net/move/dig) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Disable](https://pokemondb.net/move/disable) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Dragon Rage](https://pokemondb.net/move/dragon-rage) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Earthquake](https://pokemondb.net/move/earthquake) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Elixir](https://pokemondb.net/item/elixir) | [Bag items](mechanics.md#bag-items) |
| [Encore](https://pokemondb.net/move/encore) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Endure](https://pokemondb.net/move/endure) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Energy Root](https://pokemondb.net/item/energy-root) | [Bag items](mechanics.md#bag-items) |
| [Ether](https://pokemondb.net/item/ether) | [Bag items](mechanics.md#bag-items) |
| [Exp. Share](https://pokemondb.net/item/exp-share) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [False Swipe](https://pokemondb.net/move/false-swipe) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Fire Spin](https://pokemondb.net/move/fire-spin) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Flash Fire](https://pokemondb.net/ability/flash-fire) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Fluffy](https://pokemondb.net/ability/fluffy) | [Ability controls](mechanics.md#ability-controls) |
| [Fly](https://pokemondb.net/move/fly) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Focus Sash](https://pokemondb.net/item/focus-sash) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Full Heal](https://pokemondb.net/item/full-heal) | [Bag items](mechanics.md#bag-items) |
| [Full Restore](https://pokemondb.net/item/full-restore) | [Bag items](mechanics.md#bag-items) |
| [Future Sight](https://pokemondb.net/move/future-sight) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Growth](https://pokemondb.net/move/growth) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Gyro Ball](https://pokemondb.net/move/gyro-ball) | [Gyro Ball power](regressions.md#gyro-ball-power), [Move power and damage](mechanics.md#move-power-and-damage) |
| [Hail](https://pokemondb.net/move/hail) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Haze](https://pokemondb.net/move/haze) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Heal Powder](https://pokemondb.net/item/heal-powder) | [Bag items](mechanics.md#bag-items) |
| [Hex](https://pokemondb.net/move/hex) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Hyper Beam](https://pokemondb.net/move/hyper-beam) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Hyper Potion](https://pokemondb.net/item/hyper-potion) | [Bag items](mechanics.md#bag-items) |
| [Infiltrator](https://pokemondb.net/ability/infiltrator) | [Ability controls](mechanics.md#ability-controls) |
| [Leech Seed](https://pokemondb.net/move/leech-seed) | [Leech Seed](regressions.md#leech-seed), [Moves and turns](mechanics.md#moves-and-turns) |
| [Leppa Berry](https://pokemondb.net/item/leppa-berry) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Levitate](https://pokemondb.net/ability/levitate) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Light Screen](https://pokemondb.net/move/light-screen) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Low Kick](https://pokemondb.net/move/low-kick) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Lucky Egg](https://pokemondb.net/item/lucky-egg) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Magnitude](https://pokemondb.net/move/magnitude) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Max Potion](https://pokemondb.net/item/max-potion) | [Bag items](mechanics.md#bag-items) |
| [Max Revive](https://pokemondb.net/item/max-revive) | [Bag items](mechanics.md#bag-items) |
| [Mirror Coat](https://pokemondb.net/move/mirror-coat) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Mold Breaker](https://pokemondb.net/ability/mold-breaker) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [nature table](https://pokemondb.net/mechanics/natures) | [Game options](mechanics.md#game-options) |
| [Night Shade](https://pokemondb.net/move/night-shade) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Oran Berry](https://pokemondb.net/item/oran-berry) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Outrage](https://pokemondb.net/move/outrage) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Own Tempo](https://pokemondb.net/ability/own-tempo) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Petal Dance](https://pokemondb.net/move/petal-dance) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Pokémon Database](https://pokemondb.net/) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [Pokémon Database](https://pokemondb.net/move/brave-bird) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [Potion](https://pokemondb.net/item/potion) | [Bag items](mechanics.md#bag-items) |
| [Protect](https://pokemondb.net/move/protect) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Psystrike](https://pokemondb.net/move/psystrike) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Pursuit](https://pokemondb.net/move/pursuit) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Quick Attack](https://pokemondb.net/move/quick-attack) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Rage](https://pokemondb.net/move/rage) | [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Rain Dance](https://pokemondb.net/move/rain-dance) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Rapid Spin](https://pokemondb.net/move/rapid-spin) | [Items and field conditions](mechanics.md#items-and-field-conditions), [Moves and turns](mechanics.md#moves-and-turns) |
| [Rapidash](https://pokemondb.net/pokedex/rapidash) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Reflect](https://pokemondb.net/move/reflect) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Revive](https://pokemondb.net/item/revive) | [Bag items](mechanics.md#bag-items) |
| [Rollout](https://pokemondb.net/move/rollout) | [Move power and damage](mechanics.md#move-power-and-damage), [Moves that continue on the next turn](mechanics.md#moves-that-continue-on-the-next-turn) |
| [Sandstorm](https://pokemondb.net/move/sandstorm) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Scald](https://pokemondb.net/move/scald) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Seismic Toss](https://pokemondb.net/move/seismic-toss) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Smoke Ball](https://pokemondb.net/item/smoke-ball) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Solar Beam](https://pokemondb.net/move/solar-beam) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Soothe Bell](https://pokemondb.net/item/soothe-bell) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Spikes](https://pokemondb.net/move/spikes) | [Items and field conditions](mechanics.md#items-and-field-conditions), [Moves and turns](mechanics.md#moves-and-turns) |
| [standard ability list](https://pokemondb.net/ability) | [Ability controls](mechanics.md#ability-controls) |
| [standard move list](https://pokemondb.net/move/all) | [Secondary effects](mechanics.md#secondary-effects) |
| [Sunny Day](https://pokemondb.net/move/sunny-day) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Super Fang](https://pokemondb.net/move/super-fang) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Super Potion](https://pokemondb.net/item/super-potion) | [Bag items](mechanics.md#bag-items) |
| [Swords Dance is the only possible selection](https://pokemondb.net/move/sleep-talk) | [Sleep Talk](regressions.md#sleep-talk) |
| [Technician](https://pokemondb.net/ability/technician) | [Ability controls](mechanics.md#ability-controls) |
| [Thrash](https://pokemondb.net/move/thrash) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Thunder Wave](https://pokemondb.net/move/thunder-wave) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Toxic Spikes](https://pokemondb.net/move/toxic-spikes) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Tri Attack](https://pokemondb.net/move/tri-attack) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Trick Room](https://pokemondb.net/move/trick-room) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Type chart](https://pokemondb.net/type) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches), [Trainer switch choices](regressions.md#trainer-switch-choices), [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [U-turn](https://pokemondb.net/move/u-turn) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Venoshock](https://pokemondb.net/move/venoshock) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Vital Spirit](https://pokemondb.net/ability/vital-spirit) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Volt Absorb](https://pokemondb.net/ability/volt-absorb) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Volt Switch](https://pokemondb.net/move/volt-switch) | [Moves and turns](mechanics.md#moves-and-turns) |
| [Water Absorb](https://pokemondb.net/ability/water-absorb) | [Types, status, and abilities](mechanics.md#types-status-and-abilities) |
| [Whirlpool](https://pokemondb.net/move/whirlpool) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Wrap](https://pokemondb.net/move/wrap) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [X Accuracy](https://pokemondb.net/item/x-accuracy) | [Bag items](mechanics.md#bag-items) |
| [X Attack](https://pokemondb.net/item/x-attack) | [Bag items](mechanics.md#bag-items) |

## Pokémon Showdown and the simulator

| Source | Test or rule |
| --- | --- |
| [`@pkmn/sim`](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3) | [Berry correction](failure-audit.md#berry-correction), [Binding and escape prevention](passing-audit.md#binding-and-escape-prevention), [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat), [Counter and Mirror Coat](regressions.md#counter-and-mirror-coat), [Gyro Ball power](regressions.md#gyro-ball-power), [Item use after a transfer](mechanics.md#item-use-after-a-transfer), [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [`data/abilities.ts#L2127-L2134`](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L2127-L2134) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [`data/abilities.ts#L3239-L3252`](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L3239-L3252) | [Pickup after the turn of use](regressions.md#pickup-after-the-turn-of-use) |
| [`data/conditions.ts#L104-L120`](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L104-L120) | [Status and action order](mechanics.md#status-and-action-order) |
| [`data/conditions.ts#L136-L160`](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L136-L160) | [Replacement effects](mechanics.md#replacement-effects) |
| [`data/conditions.ts#L160-L192`](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L160-L192) | [Status and action order](mechanics.md#status-and-action-order) |
| [`data/conditions.ts#L177-L201`](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L177-L201) | [Status and action order](mechanics.md#status-and-action-order) |
| [`data/conditions.ts#L33-L39`](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L33-L39) | [Status and action order](mechanics.md#status-and-action-order) |
| [`data/items.ts#L1712-L1727`](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L1712-L1727) | [Eject Pack after an Attack boost](regressions.md#eject-pack-after-an-attack-boost), [Replacement effects](mechanics.md#replacement-effects) |
| [`data/items.ts#L3104-L3109`](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L3104-L3109) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [`data/moves.ts#L10204-L10213`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L10204-L10213) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery), [Leech Seed](regressions.md#leech-seed) |
| [`data/moves.ts#L15568-L15585`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L15568-L15585) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [`data/moves.ts#L16851-L16867`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L16851-L16867) | [Sleep Talk](regressions.md#sleep-talk), [Status and action order](mechanics.md#status-and-action-order) |
| [`data/moves.ts#L17221-L17226`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L17221-L17226) | [Solar Beam in adverse weather](regressions.md#solar-beam-in-adverse-weather) |
| [`data/moves.ts#L18185-L18205`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18185-L18205) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [`data/moves.ts#L18302-L18312`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18302-L18312) | [Replacement effects](mechanics.md#replacement-effects) |
| [`data/moves.ts#L18315-L18346`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18315-L18346) | [More than one hit](mechanics.md#more-than-one-hit) |
| [`data/moves.ts#L18324-L18340`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18324-L18340) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [`data/moves.ts#L19723-L19755`](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L19723-L19755) | [Screens and status protection](mechanics.md#screens-and-status-protection) |
| [`sim/battle-actions.ts#L1369-L1384`](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L1369-L1384) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [`sim/battle-queue.ts#L228-L236`](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-queue.ts#L228-L236) | [Priority and Speed](mechanics.md#priority-and-speed) |
| [`sim/battle.ts#L2074-L2084`](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle.ts#L2074-L2084) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [`sim/pokemon.ts#L1681-L1684`](https://github.com/smogon/pokemon-showdown/blob/master/sim/pokemon.ts#L1681-L1684) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Enigma Berry at zero HP](regressions.md#enigma-berry-at-zero-hp) |
| [Pokémon Showdown](https://github.com/smogon/pokemon-showdown/tree/master/sim) | [Item use after a transfer](mechanics.md#item-use-after-a-transfer), [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [simulator](https://github.com/pkmn/ps/tree/main/sim) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat), [Defense Berries behind a substitute](regressions.md#defense-berries-behind-a-substitute) |

## Polished Crystal documentation

| Source | Test or rule |
| --- | --- |
| [`CHANGELOG.md#L103`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L103) | [Entry hazards](mechanics.md#entry-hazards) |
| [`CHANGELOG.md#L104`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L104) | [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy), [Weather in battle](mechanics.md#weather-in-battle) |
| [`CHANGELOG.md#L104`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L104) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`CHANGELOG.md#L106`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L106) | [Secondary effects](mechanics.md#secondary-effects) |
| [`CHANGELOG.md#L124`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L124) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`CHANGELOG.md#L135`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L135) | [More than one hit](mechanics.md#more-than-one-hit) |
| [`CHANGELOG.md#L137`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L137) | [Counter and Mirror Coat](mechanics.md#counter-and-mirror-coat) |
| [`CHANGELOG.md#L138`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L138) | [Move selection and PP](mechanics.md#move-selection-and-pp) |
| [`CHANGELOG.md#L140`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L140) | [More than one hit](mechanics.md#more-than-one-hit) |
| [`CHANGELOG.md#L141`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L141) | [Replacement effects](mechanics.md#replacement-effects), [Weather in battle](mechanics.md#weather-in-battle) |
| [`CHANGELOG.md#L142`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L142) | [Capture rates](mechanics.md#capture-rates) |
| [`CHANGELOG.md#L143`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L143) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`CHANGELOG.md#L151`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L151) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery), [Cud Chew with Leppa Berry](regressions.md#cud-chew-with-leppa-berry) |
| [`CHANGELOG.md#L155`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L155) | [Cable Club](mechanics.md#cable-club), [Link trades](mechanics.md#link-trades) |
| [`CHANGELOG.md#L19`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L19) | [Cable Club](mechanics.md#cable-club) |
| [`CHANGELOG.md#L243`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L243) | [Cable Club](mechanics.md#cable-club) |
| [`CHANGELOG.md#L244`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L244) | [Battle results](mechanics.md#battle-results), [Wild items and the bag](mechanics.md#wild-items-and-the-bag) |
| [`CHANGELOG.md#L391`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L391) | [Known moves](mechanics.md#known-moves) |
| [`CHANGELOG.md#L392-L396`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L392-L396) | [Known moves](mechanics.md#known-moves) |
| [`CHANGELOG.md#L399-L405`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L399-L405) | [Locations](mechanics.md#locations) |
| [`CHANGELOG.md#L430`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L430) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`CHANGELOG.md#L527`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L527) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`CHANGELOG.md#L632`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L632) | [Berry consumption and recovery](mechanics.md#berry-consumption-and-recovery) |
| [`CHANGELOG.md#L642`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L642) | [Item loss through a substitute](regressions.md#item-loss-through-a-substitute) |
| [`CHANGELOG.md#L676`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L676) | [Weather in battle](mechanics.md#weather-in-battle) |
| [`CHANGELOG.md#L751`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L751) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [`CHANGELOG.md#L752`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L752) | [Eject Button after a switch move](regressions.md#eject-button-after-a-switch-move), [Replacement effects](mechanics.md#replacement-effects) |
| [`CHANGELOG.md#L766`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L766) | [Status and action order](mechanics.md#status-and-action-order) |
| [`CHANGELOG.md#L770-L771`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L770-L771) | [Capture rates](mechanics.md#capture-rates) |
| [`CHANGELOG.md#L793-L794`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L793-L794) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`CHANGELOG.md#L798`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L798) | [Stat stages and damage](mechanics.md#stat-stages-and-damage) |
| [`CHANGELOG.md#L868`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L868) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [`CHANGELOG.md#L906`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L906) | [Battle results](mechanics.md#battle-results) |
| [`CHANGELOG.md`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md) | [Move power and damage](mechanics.md#move-power-and-damage), [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [`CHANGELOG.md`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md) | [Limits of the comparison](failure-audit.md#limits-of-the-comparison) |
| [`FAQ.md#how-do-i-evolve-my-pokémon`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#how-do-i-evolve-my-pokémon) | [Evolution items](mechanics.md#evolution-items) |
| [`FAQ.md#L114`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L114) | [Tyrogue](mechanics.md#tyrogue) |
| [`FAQ.md#L120`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L120) | [Evolution during and after battle](mechanics.md#evolution-during-and-after-battle) |
| [`FAQ.md#L151`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L151) | [Known moves](mechanics.md#known-moves) |
| [`FAQ.md#L155`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L155) | [Locations](mechanics.md#locations) |
| [`FAQ.md`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [`FEATURES.md#battle-mechanics`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#battle-mechanics) | [Items and field conditions](mechanics.md#items-and-field-conditions), [Move power and damage](mechanics.md#move-power-and-damage), [Moves and turns](mechanics.md#moves-and-turns), [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [`FEATURES.md#L15-L21`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L15-L21) | [Trade evolution](mechanics.md#trade-evolution) |
| [`FEATURES.md#L177`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L177) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [`FEATURES.md#L211-L217`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#L211-L217) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [`FEATURES.md#L38`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L38) | [Battle results](mechanics.md#battle-results) |
| [`FEATURES.md#L50-L58`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L50-L58) | [Ghost Curse against a substitute](regressions.md#ghost-curse-against-a-substitute) |
| [`FEATURES.md#L50`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L50) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [`FEATURES.md#L54`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L54) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [`FEATURES.md#L56`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L56) | [Weather in battle](mechanics.md#weather-in-battle) |
| [`FEATURES.md#L57`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L57) | [HP loss and recovery](mechanics.md#hp-loss-and-recovery) |
| [`FEATURES.md#L60`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L60) | [Status and action order](mechanics.md#status-and-action-order) |
| [`FEATURES.md#L68`](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L68) | [Weather in battle](mechanics.md#weather-in-battle) |

## PolishedDex

| Source | Test or rule |
| --- | --- |
| [Acrobatics](https://www.polisheddex.app/moves/acrobatics) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Avalanche](https://www.polisheddex.app/moves/avalanche) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Berserk](https://www.polisheddex.app/abilities/berserk) | [Ability controls](mechanics.md#ability-controls) |
| [Blissey](https://www.polisheddex.app/pokemon/blissey) | [Maximum HP in the catch rate](regressions.md#maximum-hp-in-the-catch-rate) |
| [Bulbasaur](https://www.polisheddex.app/pokemon/bulbasaur) | [Evolution items](mechanics.md#evolution-items), [Experience and new moves](mechanics.md#experience-and-new-moves) |
| [Catch Charm](https://www.polisheddex.app/items/catchcharm) | [Capture rates](mechanics.md#capture-rates) |
| [Dive Ball](https://www.polisheddex.app/items/diveball) | [Capture rates](mechanics.md#capture-rates) |
| [Dream Ball](https://www.polisheddex.app/items/dreamball) | [Capture rates](mechanics.md#capture-rates) |
| [Dusk Ball](https://www.polisheddex.app/items/duskball) | [Capture rates](mechanics.md#capture-rates) |
| [Eevee](https://www.polisheddex.app/pokemon/eevee) | [Capture rates](mechanics.md#capture-rates) |
| [Everstone](https://www.polisheddex.app/items/everstone) | [Evolution items](mechanics.md#evolution-items) |
| [Exp. Share](https://www.polisheddex.app/items/expshare) | [Experience and new moves](mechanics.md#experience-and-new-moves) |
| [Facade](https://www.polisheddex.app/moves/facade) | [Move power and damage](mechanics.md#move-power-and-damage) |
| [Fast Ball](https://www.polisheddex.app/items/fastball) | [Capture rates](mechanics.md#capture-rates) |
| [Fire Punch](https://www.polisheddex.app/moves/firepunch) | [Game options](mechanics.md#game-options) |
| [game description](https://www.polisheddex.app/abilities/pressure) | [Pressure and the entire field](regressions.md#pressure-and-the-entire-field) |
| [game description](https://www.polisheddex.app/items/levelball) | [Capture rates](mechanics.md#capture-rates) |
| [Golem](https://www.polisheddex.app/pokemon/golem) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Heavy Ball](https://www.polisheddex.app/items/heavyball) | [Capture rates](mechanics.md#capture-rates) |
| [Hyper Potion](https://www.polisheddex.app/items/hyperpotion) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Love Ball](https://www.polisheddex.app/items/loveball) | [Capture rates](mechanics.md#capture-rates) |
| [Magic Bounce](https://www.polisheddex.app/abilities/magicbounce) | [Magic Bounce](regressions.md#magic-bounce) |
| [Magikarp](https://www.polisheddex.app/pokemon/magikarp) | [Capture rates](mechanics.md#capture-rates), [Experience and new moves](mechanics.md#experience-and-new-moves), [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Mew](https://www.polisheddex.app/pokemon/mew) | [Capture rates](mechanics.md#capture-rates), [Game options](mechanics.md#game-options) |
| [Moon Ball](https://www.polisheddex.app/items/moonball) | [Capture rates](mechanics.md#capture-rates) |
| [Net Ball](https://www.polisheddex.app/items/netball) | [Capture rates](mechanics.md#capture-rates) |
| [Octazooka](https://www.polisheddex.app/moves/octazooka) | [Secondary effects](mechanics.md#secondary-effects) |
| [Parasect](https://www.polisheddex.app/pokemon/parasect) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Polished Crystal item list](https://www.polisheddex.app/items) | [Items and field conditions](mechanics.md#items-and-field-conditions) |
| [Polished Crystal move list](https://www.polisheddex.app/moves) | [Secondary effects](mechanics.md#secondary-effects) |
| [PolishedDex](https://www.polisheddex.app/) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [PolishedDex](https://www.polisheddex.app/abilities) | [Ability controls](mechanics.md#ability-controls) |
| [PolishedDex](https://www.polisheddex.app/abilities/weakarmor) | [More than one hit](mechanics.md#more-than-one-hit) |
| [PolishedDex](https://www.polisheddex.app/items/lureball) | [Lure Ball in each build](mechanics.md#lure-ball-in-each-build) |
| [PolishedDex](https://www.polisheddex.app/tools/catchrate) | [Capture rates](mechanics.md#capture-rates) |
| [PolishedDex entry](https://www.polisheddex.app/moves/leechseed) | [Leech Seed](regressions.md#leech-seed) |
| [PolishedDex item guide](https://www.polisheddex.app/guides/evolution-items) | [Evolution items](mechanics.md#evolution-items) |
| [Quick Ball](https://www.polisheddex.app/items/quickball) | [Capture rates](mechanics.md#capture-rates) |
| [Repeat Ball](https://www.polisheddex.app/items/repeatball) | [Capture rates](mechanics.md#capture-rates) |
| [Revive](https://www.polisheddex.app/items/revive) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Shadow Ball](https://www.polisheddex.app/moves/shadowball) | [Game options](mechanics.md#game-options) |
| [Sniper](https://www.polisheddex.app/abilities/sniper) | [Ability controls](mechanics.md#ability-controls) |
| [Snorlax](https://www.polisheddex.app/pokemon/snorlax) | [Maximum HP in the catch rate](regressions.md#maximum-hp-in-the-catch-rate) |
| [Squirtle](https://www.polisheddex.app/pokemon/squirtle) | [Experience and new moves](mechanics.md#experience-and-new-moves) |
| [Strength](https://www.polisheddex.app/moves/strength) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [Super Potion](https://www.polisheddex.app/items/superpotion) | [Trainer decisions and switches](mechanics.md#trainer-decisions-and-switches) |
| [Supersonic](https://www.polisheddex.app/moves/supersonic) | [Cases that need care](catalog-audit.md#cases-that-need-care) |
| [Timer Ball](https://www.polisheddex.app/items/timerball) | [Capture rates](mechanics.md#capture-rates) |
| [Whirlpool](https://www.polisheddex.app/moves/whirlpool) | [Cases that need care](catalog-audit.md#cases-that-need-care) |

## Smogon

| Source | Test or rule |
| --- | --- |
| [Mean Look](https://www.smogon.com/dex/sm/moves/mean-look/) | [Replacement effects](mechanics.md#replacement-effects) |
| [published test results on Smogon](https://www.smogon.com/forums/threads/sword-shield-battle-mechanics-research.3655528/page-57) | [Moxie after Future Sight](regressions.md#moxie-after-future-sight), [Source of the expected result](mechanics.md#source-of-the-expected-result), [Who gets credit for Future Sight](cartridge-audit.md#who-gets-credit-for-future-sight) |
| [Smogon](https://www.smogon.com/dex/) | [Source of the expected result](mechanics.md#source-of-the-expected-result) |
| [Smogon](https://www.smogon.com/dex/sm/moves/transform/) | [Moves and abilities that copy a target](mechanics.md#moves-and-abilities-that-copy-a-target) |
| [Wrap](https://www.smogon.com/dex/sm/moves/wrap/) | [Replacement effects](mechanics.md#replacement-effects) |
