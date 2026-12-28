# Separate regression tests

**761 checks failed on [reference game 18e2f134](https://github.com/Rangi42/polishedcrystal/commit/18e2f134134f5fa2702c53451e94231fd1ee0b64).**

Of the 701 checks that failed on [8d20fd09][game-8d20fd09], 41 now pass.
The ordinary test run includes these 41 checks.
The other 660 checks still fail.
This report adds 56 checks from the ordinary run and 45 new checks.
A new entry can show a problem that also occurred in the earlier game.

The [audit of the original failures](failure-audit.md) gives the Japanese wiki references and explains corrections to the tests.
The [passing test audit](passing-audit.md) identifies differences that the original passing checks did not detect.
The [cartridge test results](cartridge-audit.md) identify the games and the limits of the comparisons.
Each row in a failure table shows one failed check.
The **Expected** column gives the rule that the test checks.
The **Actual** column gives the result from the reference game.
The **Game commit** column links to the exact game source for that observation.
The control tables show only tests that passed.
Results from other builds have a separate label.

| Test group | Failed checks | Difference on the reference game |
| --- | ---: | --- |
| [Innards Out](#innards-out) | 2 | Clefairy loses 17 HP through Magic Guard. |
| [Magic Bounce](#magic-bounce) | 3 | The game uses all PP, shows the wrong move, and does not apply Growl to the attacker. |
| [Weak Armor](#weak-armor) | 6 | Neither stat changes after a physical hit. |
| [Cud Chew](#cud-chew) | 10 | The second use of an Oran Berry restores too many HP. |
| [Pain Split](#pain-split) | 9 | The HP transfer occurs through Protect and a substitute. |
| [Brave Bird](#brave-bird) | 9 | Recoil is less than one third of the damage. The game rule needs confirmation. |
| [Skill Swap](#skill-swap) | 2 | Both abilities change after the target uses Protect. |
| [Sleep Talk](#sleep-talk) | 18 | With empty slots, Sleep Talk can call the wrong move or repeat until timeout. |
| [Return](#return) | 1 | At zero friendship, Return causes only 1 HP of damage. The game rule needs confirmation. |
| [Speed with effort value items](#speed-with-effort-value-items) | 14 | All seven items leave Speed unchanged. The holder acts too early. |
| [Dusk Ball](#dusk-ball) | 2 | The outdoor catch rate has no increase at night or in the evening. |
| [Love Ball](#love-ball) | 2 | A pair of Eevee of opposite sexes gets no increase in the catch rate. |
| [Level Ball](#level-ball) | 6 | Two catch rate increases start at higher levels than the reference thresholds. |
| [Timer Ball](#timer-ball) | 1 | After 82 complete turns the catch rate decreases from 60 to 1. |
| [Lure Ball](#lure-ball) | 1 | The rod bonus is five times the usual rate. PolishedDex specifies four times. |
| [Trainer potions](#trainer-potions) | 2 | A trainer restores 50 HP with Super Potion and 200 HP with Hyper Potion. |
| [Trainer switch choices](#trainer-switch-choices) | 3 | The trainer selects a weak reserve or misses a switch to a better reserve. |
| [Maximum HP in the catch rate](#maximum-hp-in-the-catch-rate) | 3 | An odd maximum above 255 can increase the rate. A fourth shake succeeds when it must fail. |
| [Critical capture at the rate limit](#critical-capture-at-the-rate-limit) | 2 | The critical capture limit can increase after the catch rate reaches 255. The catch still succeeds. |
| [Toxic Spikes and grounded members](#toxic-spikes-and-grounded-members) | 27 | Poison types leave the layers. Other grounded types remove them and avoid poison. |
| [Synchronize and Toxic Spikes](#synchronize-and-toxic-spikes) | 8 | Abra stays healthy. This prevents a check of Synchronize after entry. |
| [Sheer Force and Rapid Spin](#sheer-force-and-rapid-spin) | 4 | The game permits removal as in generation VIII. The tests use generation IX. |
| [Magic Guard and binding moves](#magic-guard-and-binding-moves) | 14 | The game stops on the first turn of Wrap, Fire Spin, or Whirlpool. |
| [Binding damage](#binding-damage) | 36 | The game uses a bit of the current HP to select the damage fraction. |
| [Two item messages before a move](#two-item-messages-before-a-move) | 4 | The faster member has the first message even when the other move has higher priority. |
| [Sunlight and move accuracy](#sunlight-and-move-accuracy) | 8 | In sunlight, Thunder and Hurricane use a base accuracy of 70 instead of 50. |
| [Roar with No Guard](#roar-with-no-guard) | 8 | Roar fails during Fly or Dig with No Guard on either side. |
| [Parental Bond after a substitute breaks](#parental-bond-after-a-substitute-breaks) | 8 | The second strike removes only 1 HP with Seismic Toss, Night Shade, or Super Fang. |
| [Parental Bond and an intact substitute](#parental-bond-and-an-intact-substitute) | 3 | The first strike leaves HP in the substitute. The game omits the second strike. |
| [Berserk after the last hit](#berserk-after-the-last-hit) | 3 | Berserk activates after a Berry restores HP above half on the last hit. |
| [Effects after substitute damage](#effects-after-substitute-damage) | 7 | Six effects activate when a substitute breaks. An intact substitute protects an Air Balloon. |
| [Pressure and the entire field](#pressure-and-the-entire-field) | 7 | Seven moves that affect the entire field cost 1 PP each against Pressure. |
| [Choice lock before the first move](#choice-lock-before-the-first-move) | 16 | An interrupted first selection locks the user to Tackle. The timing needs confirmation. |
| [Struggle recoil](#struggle-recoil) | 4 | Struggle removes 1 HP too few at two fractional values. |
| [Choice items from Trick](#choice-items-from-trick) | 12 | A new Choice item locks the holder to a move from before the exchange. |
| [Rage before the next action](#rage-before-the-next-action) | 2 | Rage ends before a faster hit on the next turn. |
| [Bad poison after Baton Pass](#bad-poison-after-baton-pass) | 4 | The replacement takes twice the first damage from bad poison. |
| [A trap after the opponent leaves](#a-trap-after-the-opponent-leaves) | 6 | A trap stays active after the opponent uses Baton Pass. |
| [Move history after Baton Pass](#move-history-after-baton-pass) | 5 | The game assigns the last opponent move to the replacement. |
| [Switch items and a substitute](#switch-items-and-a-substitute) | 12 | A hit on the substitute uses the switch item. |
| [Eject Button after a switch move](#eject-button-after-a-switch-move) | 12 | The attacker switches and the holder keeps the Eject Button. |
| [Red Card after a switch move](#red-card-after-a-switch-move) | 8 | A voluntary switch replaces the forced switch. Snorlax keeps the Red Card. |
| [Suction Cups and the Eject Button](#suction-cups-and-the-eject-button) | 2 | The ability of the attacker prevents the holder from leaving. |
| [Red Card before recoil and recovery](#red-card-before-recoil-and-recovery) | 4 | The attacker loses or recovers HP before the forced switch. |
| [Eject Pack after an Attack boost](#eject-pack-after-an-attack-boost) | 4 | The pack stays inactive when the lower stage is zero or positive. |
| [Infiltrator against Mist](#infiltrator-against-mist) | 9 | Mist prevents stat decreases from moves with Infiltrator. |
| [Solar Beam in adverse weather](#solar-beam-in-adverse-weather) | 12 | Solar Beam does full damage in rain, sand, and hail. |
| [Freeze in sunlight](#freeze-in-sunlight) | 14 | Ice attacks can freeze a target in sun and replace burn or poison. |
| [Survival after confusion damage](#survival-after-confusion-damage) | 8 | Confusion damage bypasses Sturdy, Focus Sash, and Focus Band. |
| [Recharge after a late hit](#recharge-after-a-late-hit) | 12 | A second hit can let the first attacker skip a recharge turn. |
| [Flinches with Covert Cloak](#flinches-with-covert-cloak) | 10 | Covert Cloak permits flinches from Stench and two held items. |
| [Flinches after a substitute breaks](#flinches-after-a-substitute-breaks) | 6 | The hit that breaks a substitute can cause the member to flinch. |
| [Protection against Poison Touch](#protection-against-poison-touch) | 4 | Poison Touch bypasses Shield Dust and Covert Cloak. |
| [Synchronize with a held orb](#synchronize-with-a-held-orb) | 4 | An orb also gives the other member a status through Synchronize. |
| [Synchronize through a substitute](#synchronize-through-a-substitute) | 8 | A substitute prevents the return of four status conditions. |
| [Magic Guard against Liquid Ooze](#magic-guard-against-liquid-ooze) | 14 | Liquid Ooze removes HP from a user with Magic Guard. |
| [Crash damage with Magic Guard](#crash-damage-with-magic-guard) | 6 | A failed Hi Jump Kick removes half the HP of a user with Magic Guard. |
| [Reckless with Flare Blitz](#reckless-with-flare-blitz) | 2 | Flare Blitz does the same damage with Reckless and Limber. |
| [Belly Drum with Contrary](#belly-drum-with-contrary) | 4 | Belly Drum accepts +6 Attack and rejects −6 Attack with Contrary. |
| [Damp on the user of Explosion](#damp-on-the-user-of-explosion) | 4 | Damp blocks Explosion only when the target has Damp. |
| [Magic Guard against Aftermath](#magic-guard-against-aftermath) | 2 | Aftermath removes one quarter of maximum HP through Magic Guard. |
| [Ghost Curse against a substitute](#ghost-curse-against-a-substitute) | 2 | Substitute blocks Curse from a Ghost type. The intended rule needs confirmation. |
| [Cud Chew with Leppa Berry](#cud-chew-with-leppa-berry) | 6 | The second PP recovery occurs on turn 3 instead of turn 2. |
| [Enigma Berry at zero HP](#enigma-berry-at-zero-hp) | 6 | A super effective hit reduces the holder to 0 HP. Enigma Berry then restores 32 HP. |
| [Defense Berries behind a substitute](#defense-berries-behind-a-substitute) | 8 | The holder uses the Berry when only the substitute takes damage. |
| [Bug Bite against a substitute](#bug-bite-against-a-substitute) | 4 | The attacker eats the Berry when the substitute takes the hit. |
| [Pickup after the turn of use](#pickup-after-the-turn-of-use) | 4 | Pickup can collect an Oran Berry one turn after the holder used it. |
| [Explosion after Unnerve ends](#explosion-after-unnerve-ends) | 14 | The game applies the hit to the user of Explosion. The target loses no HP. |
| [Unburden after item loss](#unburden-after-item-loss) | 14 | Knock Off, Thief, Trick, and Pickpocket remove the item without the Speed increase. |
| [Unburden after item receipt](#unburden-after-item-receipt) | 6 | Hitmonlee keeps double Speed after it gets a new item. |
| [Item loss through a substitute](#item-loss-through-a-substitute) | 8 | Thief and Knock Off remove an item when the substitute breaks. Pickpocket also works through an intact substitute. |
| [Armor Suit on ordinary Mewtwo](#armor-suit-on-ordinary-mewtwo) | 10 | Ordinary Mewtwo can get Armor Suit and keep its original form. |
| [Berry use after Trick](#berry-use-after-trick) | 16 | The recipient can lose its turn or faint before it uses the Berry. |
| [Berry use during Thief](#berry-use-during-thief) | 6 | The target can eat the Berry before theft. A stolen Berry can activate too late. |
| [Honey Gather at the level limits](#honey-gather-at-the-level-limits) | 11 | The chance increases too late. It never reaches 50%. |
| [Counter and Mirror Coat](#counter-and-mirror-coat) | 16 | Both moves return damage that only the substitute took. |
| [Contrary at the upper Defense limit](#contrary-at-the-upper-defense-limit) | 4 | Contrary uses the Berry and lowers the stat from +6 to +5. The item must stay with the holder. |
| [Gyro Ball power](#gyro-ball-power) | 2 | The game omits one point of power before it applies the limit of 150. |
| [Affection and survival priority](#affection-and-survival-priority) | 3 | Affection takes effect before Sturdy, Focus Sash and Focus Band. |
| [Binding after the target uses Baton Pass](#binding-after-the-target-uses-baton-pass) | 12 | The replacement cannot switch and loses 29 HP after Wrap, Fire Spin or Whirlpool. |
| [Moxie after Future Sight](#moxie-after-future-sight) | 2 | The original attacker gains one Attack stage. The cartridge reports differ by game. |
| [Life Orb damage at the maximum roll](#life-orb-damage-at-the-maximum-roll) | 4 | Both moves take 24 HP. The standard calculation gives 25 HP. |
| [Magic Bounce and Spikes](#magic-bounce-and-spikes) | 4 | The ability message appears three times. Neither team gets a layer of Spikes. |
| [A second Leech Seed message](#a-second-leech-seed-message) | 2 | The game reports evasion when the target already has a seed. |
| [Transform and target selection](#transform-and-target-selection) | 8 | Transform ignores a substitute with Infiltrator. A second copy succeeds. No Guard cannot reach a hidden target. |
| [Attack items after Transform](#attack-items-after-transform) | 14 | Mew gets the attack or critical hit bonus of the species that it copies. |
| [Quick Powder on a copy of Ditto](#quick-powder-on-a-copy-of-ditto) | 2 | Quick Powder doubles the Speed of Mew after it copies Ditto. The sources disagree. |
| [Flash Fire after a change of ability](#flash-fire-after-a-change-of-ability) | 2 | Ember keeps the Flash Fire bonus when Mew copies Guts. The cartridge report does not identify the second ability. |
| [Pressure on a move from Metronome](#pressure-on-a-move-from-metronome) | 2 | Metronome costs 1 PP when it calls Tackle against Pressure. |
| [Sketch after Metronome](#sketch-after-metronome) | 2 | Smeargle keeps Sketch when Metronome calls Swords Dance. |
| [Reversal with more than 255 HP](#reversal-with-more-than-255-hp) | 6 | Reversal changes to a lower power one HP too early at three limits. |
| [Hidden Power after Transform](#hidden-power-after-transform) | 4 | Hidden Power uses the DVs of the target after Transform. |
| [Pay Day against a substitute](#pay-day-against-a-substitute) | 2 | Pay Day adds coins if the hit breaks the substitute. |
| [Pay Day after capture and in the Battle Tower](#pay-day-after-capture-and-in-the-battle-tower) | 2 | The game pays ¥150 in each case. These comparisons depend on the game rules. |
| [Link results after two final knockouts](#link-results-after-two-final-knockouts) | 24 | One console records a win. The other console records a draw. |
| [Everstone and the evolution method](#everstone-and-the-evolution-method) | 8 | The holder evolves after three critical hits, a move check, a location check or a party check. |
| [Farfetch'd at zero HP](#farfetchd-at-zero-hp) | 2 | A fainted Farfetch'd evolves into Sirfetch'd and gains 6 HP. |
| [Three critical hits without a level](#three-critical-hits-without-a-level) | 20 | Eight species evolve at level 30. Two also lose a held item. |
| [A level on the third critical hit](#a-level-on-the-third-critical-hit) | 4 | One level can give two evolutions or a second offer after the player presses B. |
| [Leech Seed](#leech-seed) | 28 | The game uses half the calculated damage. Check the separate limits for low HP and Magic Guard. |
| [Held items after evolution](#held-items-after-evolution) | 24 | The active record or the backup keeps the item. Some items return after victory. |

## Innards Out

The [knockout tests](../tests/battles/health/innards_out.rs) use Victreebel with 17 HP.
[Innards Out](https://wiki.pokemonwiki.com/wiki/とびだすなかみ) can damage the attacker after a knockout.
[Magic Guard](https://wiki.pokemonwiki.com/wiki/マジックガード) must prevent this damage.
The [ability routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L609-L623) subtracts HP without a check for Magic Guard.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Clefairy knocks out Victreebel with Dragon Rage. | Clefairy loses 0 HP. | Clefairy loses 17 HP. | [18e2f134][game-18e2f134] <!-- test health::innards_out::player_magic_guard_prevents_damage_from_the_knockout --> <!-- observed 17, expected 0 --> |
| Opponent. Clefairy knocks out Victreebel with Dragon Rage. | Clefairy loses 0 HP. | Clefairy loses 17 HP. | [18e2f134][game-18e2f134] <!-- test health::innards_out::opponent_magic_guard_prevents_damage_from_the_knockout --> <!-- observed 17, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Snorlax uses Quick Attack. Victreebel has 10 HP. | Snorlax loses 10 HP. |
| Kangaskhan knocks out Victreebel with one hit or two hits. | Kangaskhan loses 17 HP for one hit and 53 HP for two hits. |
| Victreebel survives the hit, has Chlorophyll, or faints from a burn. | The attacker loses 0 HP. |
| Koffing has Neutralizing Gas. | Koffing loses 0 HP. |

The [Quick Attack test](../tests/battles/abilities/innards_out.rs) and the Dragon Rage controls complete the battle on [18e2f134][game-18e2f134].
The previous crash no longer occurs.

## Magic Bounce

In the [tests for issue 1763](../tests/battles/abilities/magic_bounce.rs), Espeon uses Splash first.
Eevee then uses Growl with 3 PP.
[Magic Bounce](https://www.polisheddex.app/abilities/magicbounce) must reflect Growl once.
Refer to [issue 1763](https://github.com/Rangi42/polishedcrystal/issues/1763).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| PP for Growl after the turn | 2 PP remain. | 0 PP remain. | [18e2f134][game-18e2f134] <!-- test abilities::magic_bounce::reflected_move_costs_one_pp --> <!-- observed 0, expected 2 --> |
| Attack change for Eevee | −1 stage | 0 stages | [18e2f134][game-18e2f134] <!-- test abilities::magic_bounce::reflects_growl --> <!-- observed 0, expected -1 --> |
| Message `Foe Eevee used Splash!` | 0 occurrences | 3 occurrences | [18e2f134][game-18e2f134] <!-- test abilities::magic_bounce::reflection_does_not_announce_the_targets_move_for_the_foe --> <!-- observed unexpected text "Foe Eevee used Splash!" in [ --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Espeon has Magic Bounce. | The Attack of Espeon does not decrease. |
| Espeon has Synchronize. | Growl costs 1 PP. Only the Attack of Espeon decreases. |
| Eevee uses Tackle against Magic Bounce. | Espeon loses HP. |

## Weak Armor

In the [tests](../tests/battles/abilities/weak_armor.rs), Tackle removes HP from Kabuto.
[Weak Armor](https://www.polisheddex.app/abilities/weakarmor) must change two stats after a physical hit.
The [Bonemerang tests](../tests/battles/hits/reaction.rs) check [both hits](https://bulbapedia.bulbagarden.net/wiki/Weak_Armor_(Ability)) on each side.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Defense change after Tackle | −1 stage | 0 stages | [18e2f134][game-18e2f134] <!-- test abilities::weak_armor::physical_damage_lowers_defense --> <!-- observed 0, expected -1 --> |
| Speed change after Tackle | +2 stages | 0 stages | [18e2f134][game-18e2f134] <!-- test abilities::weak_armor::physical_damage_raises_speed_by_two --> <!-- observed 0, expected 2 --> |
| Defense of the player after two hits | −2 stages | 0 stages | [18e2f134][game-18e2f134] <!-- test hits::reaction::player_weak_armor_changes_defense_on_both_hits --> <!-- observed 0, expected -2 --> |
| Speed of the player after two hits | +4 stages | 0 stages | [18e2f134][game-18e2f134] <!-- test hits::reaction::player_weak_armor_changes_speed_on_both_hits --> <!-- observed 0, expected 4 --> |
| Defense of the opponent after two hits | −2 stages | 0 stages | [18e2f134][game-18e2f134] <!-- test hits::reaction::opponent_weak_armor_changes_defense_on_both_hits --> <!-- observed 0, expected -2 --> |
| Speed of the opponent after two hits | +4 stages | 0 stages | [18e2f134][game-18e2f134] <!-- test hits::reaction::opponent_weak_armor_changes_speed_on_both_hits --> <!-- observed 0, expected 4 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Water Gun hits Kabuto with Weak Armor. | Defense and Speed stay at 0 stages. |
| Tackle hits Kabuto with Swift Swim. | Defense and Speed stay at 0 stages. |
| Bonemerang hits Kabuto with Swift Swim on each side. | Defense and Speed stay at 0 stages. |

**Diagnostic data.** The same two checks failed with the game menu on each side.
At the start of `WeakArmorAbility`, register B had the ability number 112.
The category of Tackle was 0.

[BattleJumptable](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/battle.asm#L342-L362) writes the ability number to register B before the call.
[WeakArmorAbility](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L1143-L1147) reads B as the move category.
In a separate build, the routine restored the saved registers before the call.
All six Weak Armor checks and their controls passed on that build.

## Cud Chew

[Cud Chew](https://pokemondb.net/ability/cud-chew) must repeat the berry effect at the end of the next turn.
In the [tests](../tests/battles/abilities/cud_chew.rs), Dragon Rage causes the first use of the berry.
The [second group](../tests/battles/berries/cud_chew.rs) starts Farigiraf at 137 HP with an Oran Berry.
The first hit and the first recovery leave 107 HP.
A second hit removes 40 HP in some tests.

The [Bug Bite tests](../tests/battles/berries/repeat_effects.rs) give the attacker an Oran Berry from the target.
If the attacker uses two Berries on turn 1, [Cud Chew](https://bulbapedia.bulbagarden.net/wiki/Cud_Chew_(Ability)#Effect) must repeat only the last effect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Second Oran Berry at 80 HP | Gain 10 HP. End with 90 HP. | Gain 80 HP. End with 160 HP. | [18e2f134][game-18e2f134] <!-- test abilities::cud_chew::restores_ten_more_hp_on_the_next_turn --> <!-- observed 160, expected 90 --> |
| Second Oran Berry at 50 HP | Gain 10 HP. End with 60 HP. | Gain 50 HP. End with 100 HP. | [18e2f134][game-18e2f134] <!-- test abilities::cud_chew::the_second_oran_heal_is_independent_of_hp --> <!-- observed 100, expected 60 --> |
| Player. Farigiraf has 107 HP on turn 2. | Farigiraf gains 10 HP and finishes with 117 HP. | Farigiraf has 195 HP. | [18e2f134][game-18e2f134] <!-- test berries::cud_chew::player_oran_repeats_once_above_half --> <!-- observed 195, expected 117 --> |
| Player. Farigiraf has 67 HP on turn 2. | Farigiraf gains 10 HP and finishes with 77 HP. | Farigiraf has 134 HP. | [18e2f134][game-18e2f134] <!-- test berries::cud_chew::player_oran_repeats_once_after_more_damage --> <!-- observed 134, expected 77 --> |
| Opponent. Farigiraf has 107 HP on turn 2. | Farigiraf gains 10 HP and finishes with 117 HP. | Farigiraf has 195 HP. | [18e2f134][game-18e2f134] <!-- test berries::cud_chew::opponent_oran_repeats_once_above_half --> <!-- observed 195, expected 117 --> |
| Opponent. Farigiraf has 67 HP on turn 2. | Farigiraf gains 10 HP and finishes with 77 HP. | Farigiraf has 134 HP. | [18e2f134][game-18e2f134] <!-- test berries::cud_chew::opponent_oran_repeats_once_after_more_damage --> <!-- observed 134, expected 77 --> |
| Player. Bug Bite takes an Oran Berry. Farigiraf has 60 HP. | The next use of Oran gives 70 HP in total. | Farigiraf has 120 HP. | [18e2f134][game-18e2f134] <!-- test berries::repeat_effects::player_repeats_a_stolen_oran --> <!-- observed 120, expected 70 --> |
| Player. Farigiraf uses Sitrus first and Oran second. It has 118 HP. | The next use of Oran gives 128 HP in total. | Farigiraf has 195 HP. | [18e2f134][game-18e2f134] <!-- test berries::repeat_effects::player_the_second_berry_is_oran --> <!-- observed 195, expected 128 --> |
| Opponent. Bug Bite takes an Oran Berry. Farigiraf has 60 HP. | The next use of Oran gives 70 HP in total. | Farigiraf has 120 HP. | [18e2f134][game-18e2f134] <!-- test berries::repeat_effects::opponent_repeats_a_stolen_oran --> <!-- observed 120, expected 70 --> |
| Opponent. Farigiraf uses Sitrus first and Oran second. It has 118 HP. | The next use of Oran gives 128 HP in total. | Farigiraf has 195 HP. | [18e2f134][game-18e2f134] <!-- test berries::repeat_effects::opponent_the_second_berry_is_oran --> <!-- observed 195, expected 128 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| First Oran Berry at 70 HP | HP increases to 80. |
| Time of the Cud Chew message | The message occurs on turn 2 only. |
| Second Sitrus Berry at 88 HP | HP increases to 136. |
| Either berry without Cud Chew | The second recovery does not occur. |
| Farigiraf has Sap Sipper. Dragon Rage hits again. | Farigiraf keeps 67 HP. There is no second recovery. |
| Farigiraf has Cud Chew. The second Sitrus Berry starts at 145 HP. | Farigiraf gains 48 HP and finishes with 193 HP. |
| Farigiraf has Cud Chew. The second Figy Berry starts at 113 HP. | Farigiraf gains 65 HP and finishes with 178 HP. |
| Farigiraf leaves before the second use. | There is no second recovery on the bench or on return. |
| Farigiraf uses Oran first and Sitrus second. It has 118 HP. | Sitrus restores 48 HP on turn 2. Farigiraf has 166 HP. |
| Farigiraf has Armor Tail. Bug Bite takes an Oran Berry. | Farigiraf keeps 60 HP on turn 2. |

The [recovery routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3668-L3683) reads the effect code.
The [Oran Berry entry](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/items/attributes.asm#L144-L145) also gives a fixed recovery of 10 HP.
A comparison build loaded this value before the second recovery.
All eight initial tests and 32 additional tests passed on that build.

The same comparison build passed all 18 checks for stolen Berries and the order of use.

## Pain Split

The [tests](../tests/battles/moves/pain_split.rs) use the [standard rule for Pain Split](https://bulbapedia.bulbagarden.net/wiki/Pain_Split_(move)).
Protect and a substitute must prevent the HP transfer.
Each pair of values gives the player HP first and the opponent HP second.
The [Crobat tests](../tests/battles/health/pain_split.rs) use 140 HP for Crobat and 83 HP for Mew.
Substitute decreases the HP of Mew to 40 before Pain Split.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Squirtle uses Protect against Gastly. | 40 HP and 100 HP | 70 HP and 70 HP | [18e2f134][game-18e2f134] <!-- test moves::pain_split::protect_prevents_the_hp_transfer --> <!-- observed (70, 70), expected (40, 100) --> |
| Gastly uses Pain Split against the player with Protect. | 100 HP and 40 HP | 70 HP and 70 HP | [18e2f134][game-18e2f134] <!-- test moves::pain_split::protect_prevents_the_transfer_to_the_opponent --> <!-- observed (70, 70), expected (100, 40) --> |
| Squirtle has a substitute before Pain Split. | 40 HP and 90 HP | 65 HP and 65 HP | [18e2f134][game-18e2f134] <!-- test moves::pain_split::a_substitute_prevents_the_hp_transfer --> <!-- observed (65, 65), expected (40, 90) --> |
| Player. Crobat has Inner Focus. Mew uses a substitute. | Crobat has 140 HP. Mew has 40 HP. | Each Pokémon has 90 HP. | [18e2f134][game-18e2f134] <!-- test health::pain_split::player_inner_focus_cannot_bypass_a_substitute --> <!-- observed (90, 90), expected (140, 40) --> |
| Player. Crobat has Infiltrator. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [18e2f134][game-18e2f134] <!-- test health::pain_split::player_infiltrator_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Player. Crobat has Inner Focus. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [18e2f134][game-18e2f134] <!-- test health::pain_split::player_inner_focus_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Opponent. Crobat has Inner Focus. Mew uses a substitute. | Crobat has 140 HP. Mew has 40 HP. | Each Pokémon has 90 HP. | [18e2f134][game-18e2f134] <!-- test health::pain_split::opponent_inner_focus_cannot_bypass_a_substitute --> <!-- observed (90, 90), expected (140, 40) --> |
| Opponent. Crobat has Infiltrator. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [18e2f134][game-18e2f134] <!-- test health::pain_split::opponent_infiltrator_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Opponent. Crobat has Inner Focus. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [18e2f134][game-18e2f134] <!-- test health::pain_split::opponent_inner_focus_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Neither side uses Protect. | 40 HP and 100 HP become 70 HP and 70 HP on either side. |
| Gastly is underground. | 40 HP and 100 HP stay the same. |
| Squirtle uses Protect against Tackle. | Squirtle loses 0 HP. |
| Crobat has Infiltrator. Mew has a substitute. | Each Pokémon has 90 HP. |
| Crobat has Inner Focus. Mew uses Splash. | Each Pokémon has 111 HP. |

**Diagnostic data.** The game shows `Foe Squirtle protected itself!` before `The battlers shared pain!`.
The [move routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/pain_split.asm#L1-L6) checks for a hidden target.
The [hidden target check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L6464-L6468) covers Fly and Dig.

A comparison build checked the move failure flag and the substitute before the HP transfer.
All 66 HP tests for Pain Split and the eight initial tests for the move passed in that build.

## Brave Bird

**The rule for Polished Crystal needs confirmation.**
[Brave Bird](https://pokemondb.net/move/brave-bird) has recoil.
The [Japanese article on Brave Bird](https://wiki.pokemonwiki.com/wiki/ブレイブバード) specifies one third in generation IV and 33% from generation V.
Generation IV discards the fraction. The later rule rounds to the nearest integer.
Both rules give the expected values in this table.
The [game features](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/FEATURES.md#battle-mechanics) specify this amount for Double-Edge and Flare Blitz.
They do not specify the amount for Brave Bird.

| Failed check | Expected under the standard rule | Actual | Game commit |
| --- | --- | --- | --- |
| [Brave Bird](../tests/battles/moves/brave_bird.rs) removes 118 HP from Snorlax. | Aerodactyl loses 39 HP. | Aerodactyl loses 29 HP. | [18e2f134][game-18e2f134] <!-- test moves::brave_bird::recoil_costs_one_third_of_damage --> <!-- observed 29, expected 39 --> |
| Player. Aerodactyl has Unnerve. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [18e2f134][game-18e2f134] <!-- test health::recoil::player_brave_bird_cost_depends_on_the_last_twelve_hp --> <!-- observed 3, expected 4 --> |
| Player. Clefairy has Cute Charm. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [18e2f134][game-18e2f134] <!-- test health::recoil::player_brave_bird_cute_charm_permits_recoil --> <!-- observed 3, expected 4 --> |
| Opponent. Aerodactyl has Unnerve. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [18e2f134][game-18e2f134] <!-- test health::recoil::opponent_brave_bird_cost_depends_on_the_last_twelve_hp --> <!-- observed 3, expected 4 --> |
| Opponent. Clefairy has Cute Charm. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [18e2f134][game-18e2f134] <!-- test health::recoil::opponent_brave_bird_cute_charm_permits_recoil --> <!-- observed 3, expected 4 --> |
| Player. The substitute loses 28 HP. | Mew loses 9 HP. | Mew loses 7 HP. | [18e2f134][game-18e2f134] <!-- test health::substitute::player_brave_bird_recoil_on_a_break --> <!-- observed 7, expected 9 --> |
| Player. The substitute loses 15 HP. | Mew loses 5 HP. | Mew loses 3 HP. | [18e2f134][game-18e2f134] <!-- test health::substitute::player_brave_bird_recoil_on_a_partial_hit --> <!-- observed 3, expected 5 --> |
| Opponent. The substitute loses 28 HP. | Mew loses 9 HP. | Mew loses 7 HP. | [18e2f134][game-18e2f134] <!-- test health::substitute::opponent_brave_bird_recoil_on_a_break --> <!-- observed 7, expected 9 --> |
| Opponent. The substitute loses 15 HP. | Mew loses 5 HP. | Mew loses 3 HP. | [18e2f134][game-18e2f134] <!-- test health::substitute::opponent_brave_bird_recoil_on_a_partial_hit --> <!-- observed 3, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Aerodactyl has Rock Head. | Aerodactyl loses 0 HP. |
| Aerodactyl uses Double-Edge without Rock Head. | Recoil is one third of the damage. |
| Mew has 1 HP. Brave Bird knocks out Mew. | Aerodactyl loses 1 HP. |
| The user has Magic Guard or Rock Head. Mew loses 12 HP. | The user keeps all its HP. |
| Mew has 12 HP. Double-Edge or Flare Blitz knocks out Mew. | The user loses 4 HP. |
| A substitute has 28 HP. Double-Edge breaks it. | Mew loses 9 HP. Tentacool keeps its HP. |

The [tests with Mew](../tests/battles/health/recoil.rs) use the actual HP loss on the last hit.
The [recoil routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5915-L5936) applies the same fraction to Brave Bird and Take Down.
A comparison build used the fraction for Double-Edge with Brave Bird.
All 90 recoil tests passed in that build.

The [substitute tests](../tests/battles/health/substitute.rs) check the HP of Tentacool and its substitute separately.
The same comparison build passed all 76 substitute tests and all three original Brave Bird tests.

## Skill Swap

In the [tests](../tests/battles/moves/skill_swap.rs), Eevee has Run Away and Koffing has Levitate.
[Skill Swap](https://bulbapedia.bulbagarden.net/wiki/Skill_Swap_(move)) must respect Protect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Ability of Eevee after Koffing uses Protect | Run Away | Levitate | [18e2f134][game-18e2f134] <!-- test moves::skill_swap::protect_keeps_the_users_original_ability --> <!-- observed LEVITATE, expected RUN_AWAY --> |
| Ability of Koffing after it uses Protect | Levitate | Run Away | [18e2f134][game-18e2f134] <!-- test moves::skill_swap::protect_keeps_the_opponents_original_ability --> <!-- observed RUN_AWAY, expected LEVITATE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Koffing uses Splash. | Eevee gets Levitate. |
| Koffing uses Splash. | Koffing gets Run Away. |

**Diagnostic data.** The game shows `Foe Koffing protected itself!` before `The battlers swapped abilities!`.

## Sleep Talk

The [tests](../tests/battles/moves/sleep_talk.rs) put Sleep Talk in slot 1 and Swords Dance in slot 2.
[Swords Dance is the only possible selection](https://pokemondb.net/move/sleep-talk).
The user is asleep.

The [slot tests](../tests/battles/status/sleep_talk.rs) put Sleep Talk and Swords Dance in each possible pair of slots.
Slot numbers start at 1.
Dig and Fly fill other occupied slots in that order.
The [selection rule](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L16851-L16867) excludes both charge moves.
The original checks measure the Attack change.
The slot tests also check the name of the move and the PP cost.

The member knows three moves. Sleep Talk can select itself if it comes immediately after Swords Dance.
The test checks for three consecutive messages for Sleep Talk.
A timeout alone cannot give this failure.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Two moves | Swords Dance. Attack +2. | Empty slot 4. Attack 0. | [18e2f134][game-18e2f134] <!-- test moves::sleep_talk::uses_the_other_move_during_sleep --> <!-- observed 0, expected 2 --> |
| Three moves, with Dig in slot 3 | Swords Dance. Attack +2. | Dig. Attack 0. | [18e2f134][game-18e2f134] <!-- test moves::sleep_talk::uses_the_only_eligible_move_in_three_slots --> <!-- observed 0, expected 2 --> |
| Player. 2 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_two_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 2 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 3 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_two_moves_talk_in_2_dance_in_1 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 3 contains Dig. Dig fails. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_three_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_three_moves_talk_in_1_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_three_moves_talk_in_2_dance_in_1 --> <!-- observed Sleep Talk repeated at least three times --> |
| Player. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_three_moves_talk_in_2_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 2 contains Dig. Dig fails. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_three_moves_talk_in_3_dance_in_1 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 2. | Slot 2. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::player_three_moves_talk_in_3_dance_in_2 --> <!-- observed Sleep Talk repeated at least three times --> |
| Opponent. 2 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_two_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 2 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 3 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_two_moves_talk_in_2_dance_in_1 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 3 contains Dig. Dig fails. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_three_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_three_moves_talk_in_1_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_three_moves_talk_in_2_dance_in_1 --> <!-- observed Sleep Talk repeated at least three times --> |
| Opponent. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_three_moves_talk_in_2_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 2 contains Dig. Dig fails. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_three_moves_talk_in_3_dance_in_1 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 2. | Slot 2. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [18e2f134][game-18e2f134] <!-- test status::sleep_talk::opponent_three_moves_talk_in_3_dance_in_2 --> <!-- observed Sleep Talk repeated at least three times --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Four moves, with Dig and Fly in slots 3 and 4 | Sleep Talk selects Swords Dance. Attack increases by two stages. |
| The user is awake | Attack stays at stage 0. |
| Four moves on either side. All 12 pairs of slots per side. | Sleep Talk calls Swords Dance. Attack increases by two stages. Only Sleep Talk loses PP. |
| Swords Dance has 0 PP or 1 PP. | Sleep Talk can call Swords Dance. The PP of Swords Dance do not change. |
| Only Dig, Fly, and Metronome, Sketch, or Solar Beam are available. | Sleep Talk fails. |
| The user wakes on this turn. | Sleep Talk cannot increase Attack. |

The battle menus gave the same three selections.
The [selection loop](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/sleep_talk.asm) stops at the first empty slot.
The next loop reads the flags as if all four slots had moves.

In a separate build, the loop shifted the flags once for each of the four slots, including the empty slots.
All 54 slot tests and all seven original tests passed in that build.

## Return

The [tests](../tests/battles/moves/return.rs) use Raichu at level 100 against Eevee at level 50 for the minimum value.
[Generation III and later games](https://bulbapedia.bulbagarden.net/wiki/Return_(move)) use a minimum power of 1.
Generation II permits zero power.
The intended minimum for Polished Crystal needs confirmation.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Zero friendship | 3 or 4 HP of damage for power 1. | 1 HP of damage. | [18e2f134][game-18e2f134] <!-- test moves::r#return::minimum_power_at_zero_friendship --> <!-- observed expected 3 or 4 HP for power 1, got 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Two friendship points | The damage is in the range of 3 to 4 HP. |
| 159 friendship points | The move has 101 power. |
| 160 or 255 friendship points | The move has 102 power. |

## Speed with effort value items

The [item descriptions](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/items/descriptions.asm#L1208-L1241) specify a Speed reduction.
The [Power item rule](https://bulbapedia.bulbagarden.net/wiki/Power_item#Effect) and the [Macho Brace rule](https://bulbapedia.bulbagarden.net/wiki/Macho_Brace#Effect) specify half Speed.
Mew has 120 Speed. Eevee has 75 Speed.
Both use Splash.
The [tests](../tests/battles/support/items.rs) check the effective Speed and the action order in separate battles.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| [Macho Brace](../tests/battles/items/macho_brace.rs) speed | 60 | 120 | [18e2f134][game-18e2f134] <!-- test items::macho_brace::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Macho Brace](../tests/battles/items/macho_brace.rs) action order | Eevee acts first. | Mew acts first. | [18e2f134][game-18e2f134] <!-- test items::macho_brace::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Weight](../tests/battles/items/power_weight.rs) speed | 60 | 120 | [18e2f134][game-18e2f134] <!-- test items::power_weight::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Weight](../tests/battles/items/power_weight.rs) action order | Eevee acts first. | Mew acts first. | [18e2f134][game-18e2f134] <!-- test items::power_weight::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Bracer](../tests/battles/items/power_bracer.rs) speed | 60 | 120 | [18e2f134][game-18e2f134] <!-- test items::power_bracer::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Bracer](../tests/battles/items/power_bracer.rs) action order | Eevee acts first. | Mew acts first. | [18e2f134][game-18e2f134] <!-- test items::power_bracer::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Belt](../tests/battles/items/power_belt.rs) speed | 60 | 120 | [18e2f134][game-18e2f134] <!-- test items::power_belt::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Belt](../tests/battles/items/power_belt.rs) action order | Eevee acts first. | Mew acts first. | [18e2f134][game-18e2f134] <!-- test items::power_belt::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Lens](../tests/battles/items/power_lens.rs) speed | 60 | 120 | [18e2f134][game-18e2f134] <!-- test items::power_lens::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Lens](../tests/battles/items/power_lens.rs) action order | Eevee acts first. | Mew acts first. | [18e2f134][game-18e2f134] <!-- test items::power_lens::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Band](../tests/battles/items/power_band.rs) speed | 60 | 120 | [18e2f134][game-18e2f134] <!-- test items::power_band::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Band](../tests/battles/items/power_band.rs) action order | Eevee acts first. | Mew acts first. | [18e2f134][game-18e2f134] <!-- test items::power_band::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Anklet](../tests/battles/items/power_anklet.rs) speed | 60 | 120 | [18e2f134][game-18e2f134] <!-- test items::power_anklet::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Anklet](../tests/battles/items/power_anklet.rs) action order | Eevee acts first. | Mew acts first. | [18e2f134][game-18e2f134] <!-- test items::power_anklet::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew with no item | Speed is 120. Mew acts first. |
| Mew with Iron Ball | Eevee acts first. |
| Macho Brace after a win against Magikarp | The holder gets 2 Speed effort values. |
| Each Power item after a win against Magikarp | The holder gets 8 extra effort values for the applicable stat. The maximum is 252. |

The [item checks in `GetSpeed`](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L390-L415) include Iron Ball, Quick Powder, and Choice Scarf.
There is no check for the seven items in the failure table.

## Dusk Ball

The target is a healthy [Eevee](https://www.polisheddex.app/pokemon/eevee) at full HP.
Its base catch rate is 45. The usual modified rate is 15.
The [tests](../tests/battles/bag/dusk_ball.rs) read the modified rate before the first shake.
[PolishedDex](https://www.polisheddex.app/items/duskball) specifies three times the usual rate in a cave, at night, or in the evening.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Outdoors at night | 45 | 15 | [18e2f134][game-18e2f134] <!-- test bag::dusk_ball::triples_the_rate_at_night --> <!-- observed Some(15), expected Some(45) --> |
| Outdoors in the evening | 45 | 15 | [18e2f134][game-18e2f134] <!-- test bag::dusk_ball::triples_the_rate_in_the_evening --> <!-- observed Some(15), expected Some(45) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Outdoors in the morning or in daylight | 15 |
| In a cave in daylight | 45 |

The [clock routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/rtc/rtc.asm#L1-L10) stores the [time code](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/constants/ram_constants.asm#L186-L192).
The trace gives 2 for night and 3 for the evening.
The [ball routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L510-L524) compares these codes with 4 and 8.
A local test build used 2 and 3. All five checks passed on that build.

## Love Ball

The [Love Ball rule](https://www.polisheddex.app/items/loveball) specifies an eightfold increase for the same species and opposite sexes.
The [tests](../tests/battles/bag/love_ball.rs) use the usual modified rate of 15 at full HP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Male Eevee against female Eevee | 120 | 15 | [18e2f134][game-18e2f134] <!-- test bag::love_ball::same_species_and_opposite_sexes_get_the_bonus --> <!-- observed Some(15), expected Some(120) --> |
| Female Eevee against male Eevee | 120 | 15 | [18e2f134][game-18e2f134] <!-- test bag::love_ball::the_female_player_can_also_get_the_bonus --> <!-- observed Some(15), expected Some(120) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Two male Eevee | 15 |
| Male Squirtle against female Eevee | 15 |
| Two Mew with no gender | 15 |

The [species check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L355-L386) compares a species bit with the full form byte of the target.
A local test build compared only the species bit on each side.
All five checks passed on that build.

## Level Ball

The [tests](../tests/battles/bag/level_ball.rs) use a level 10 Eevee at full HP.
The [rule from generation VII](https://wiki.pokemonwiki.com/wiki/レベルボール) gives four times the usual rate at level 20.
It gives eight times the usual rate at level 40.
The [game description](https://www.polisheddex.app/items/levelball) does not give exact thresholds.
The intended thresholds in Polished Crystal need confirmation.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player at level 20 | 60 | 30 | [18e2f134][game-18e2f134] <!-- test bag::level_ball::exactly_twice_the_level_gives_four_times_the_rate --> <!-- observed Some(30), expected Some(60) --> |
| Player at level 21 | 60 | 30 | [18e2f134][game-18e2f134] <!-- test bag::level_ball::one_above_double_gives_four_times_the_rate --> <!-- observed Some(30), expected Some(60) --> |
| Player at level 40 | 120 | 60 | [18e2f134][game-18e2f134] <!-- test bag::level_ball::exactly_four_times_the_level_gives_eight_times_the_rate --> <!-- observed Some(60), expected Some(120) --> |
| Player at level 41 | 120 | 60 | [18e2f134][game-18e2f134] <!-- test bag::level_ball::level_41_gives_eight_times_the_rate_against_level_10 --> <!-- observed Some(60), expected Some(120) --> |
| Player at level 42 | 120 | 60 | [18e2f134][game-18e2f134] <!-- test bag::level_ball::level_42_gives_eight_times_the_rate_against_level_10 --> <!-- observed Some(60), expected Some(120) --> |
| Player at level 43 | 120 | 60 | [18e2f134][game-18e2f134] <!-- test bag::level_ball::level_43_gives_eight_times_the_rate_against_level_10 --> <!-- observed Some(60), expected Some(120) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Player at level 10 | 15 |
| Player at level 11 or 19 | 30 |
| Player at level 22 or 39 | 60 |
| Player at level 44 | 120 |

The [game routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L405-L422) divides the player level by two after each increase.
It stops at equal levels after each division.
This result agrees with the Level Ball rule through generation IV.
A local test build accepted equality after the first increase.
All 12 checks passed on that build.

## Timer Ball

The [Timer Ball rule](https://www.polisheddex.app/items/timerball) gives a maximum multiplier of four after ten complete turns.
The [game change log](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/CHANGELOG.md#L770) gives the increase for each turn.
The [tests](../tests/battles/bag/timer_ball.rs) use a healthy Eevee at full HP.
The test for a late turn sets the turn count on a copy of the emulator.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Turn 83, after 82 complete turns | 60 | 1 | [18e2f134][game-18e2f134] <!-- test bag::timer_ball::the_rate_stays_at_the_cap_after_82_turns --> <!-- observed 1, expected 60 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| First turn | 15 |
| Second turn | 19 |
| After 10, 11, or 81 complete turns | 60 |

A separate battle confirmed the result without a change to the turn count.
Each member used Splash 40 times, Growl 40 times, and Swords Dance once.
The player threw a Timer Ball on turns 82 and 83.
Both first shakes failed. Eevee had 130 of 130 HP for both throws.
The first rate was 60. The second rate was 1.

The [routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L439-L454) adds 10 to three times the count of complete turns.
At 82 turns, the result is 256. A byte holds 0 for this result.
A local test build limited the count before the calculation.
Both throws had a rate of 60 on that build.

## Lure Ball

The [tests](../tests/battles/bag/lure_ball.rs) use the [PolishedDex multiplier](https://www.polisheddex.app/items/lureball) of four.
The target is an Eevee at full HP with a usual modified rate of 15.
The encounter type is the only variable.
The intended multiplier needs confirmation.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Rod encounter | 60 | 75 | [18e2f134][game-18e2f134] <!-- test bag::lure_ball::quadruples_the_rate_with_a_rod --> <!-- observed Some(75), expected Some(60) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| On land | 15 |
| With Surf | 15 |

The [ball routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L296-L303) specifies a multiplier of five.
The [Japanese article on Lure Ball](https://wiki.pokemonwiki.com/wiki/ルアーボール) gives five for generation VII and four for generation VIII.
[Sun and Moon](https://bulbapedia.bulbagarden.net/wiki/Lure_Ball#Effect) use five. Sword and Shield use four.
This difference can be a documentation error.

## Trainer potions

Each [trainer test](../tests/battles/ai/medicine.rs) starts at 1 HP. The player uses Splash.
The [item descriptions](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/items/descriptions.asm#L440-L448) specify the HP increase for each item.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Falkner uses Super Potion on Eevee. | 61 HP after a 60 HP increase. | 51 HP after a 50 HP increase. | [18e2f134][game-18e2f134] <!-- test ai::medicine::the_super_potion_restores_sixty_hp --> <!-- observed 51, expected 61 --> |
| Whitney uses Hyper Potion on Snorlax. | 121 HP after a 120 HP increase. | 201 HP after a 200 HP increase. | [18e2f134][game-18e2f134] <!-- test ai::medicine::the_hyper_potion_restores_120_hp --> <!-- observed 201, expected 121 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player uses a [Super Potion](../tests/battles/bag/super_potion.rs) at 10 HP. | The member has 70 HP. |
| The player uses a [Hyper Potion](../tests/battles/bag/hyper_potion.rs) at 10 HP. | The member has 130 HP. |
| The opponent uses Max Potion on Snorlax. | Snorlax has full HP. |
| Falkner and Whitney have a member at full HP. | Each trainer selects Dragon Rage. |

The [trainer decision](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/ai/items.asm#L357-L369) sets the correct increase.
The [item routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/ai/items.asm#L525-L533) then replaces 60 with 50 and 120 with 200.

**Local check**

A test build of [8d20fd09][game-8d20fd09] omitted only the two replacement instructions.
All 32 selected tests passed on that build.
The selection included all trainer item tests and the four Bag groups for these medicines.

## Trainer switch choices

The [replacement tests](../tests/battles/ai/reserves.rs) give both reserves Tackle.
The first opponent faints. One reserve resists the attack. The other reserve has a double weakness.
The [type chart](https://pokemondb.net/type) gives these type effects.

The voluntary switch test uses Cal against Charizard. Parasect has Tackle. Golem has Rock Slide.
The seed selects the random values for the decision.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Charmander defeats Eevee with Ember. | Golem enters from slot 3. | Parasect enters from slot 2. | [18e2f134][game-18e2f134] <!-- test ai::reserves::fire_selects_resistant_golem_in_slot_three --> <!-- observed PARASECT, expected GOLEM --> |
| Squirtle defeats Eevee with Water Gun. | Parasect enters from slot 3. | Golem enters from slot 2. | [18e2f134][game-18e2f134] <!-- test ai::reserves::water_selects_resistant_parasect_in_slot_three --> <!-- observed GOLEM, expected PARASECT --> |
| Cal can switch before the attack. The seed is 1. | Cal selects Golem in slot 2. | Parasect uses Tackle. | [18e2f134][game-18e2f134] <!-- test ai::reserves::switches_out_of_a_double_weakness_for_a_resistant_target --> <!-- observed Some(Move(TACKLE)), expected Some(Switch(2)) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Golem is in slot 2 after Ember. | Golem enters the battle. |
| Parasect is in slot 2 after Water Gun. | Parasect enters the battle. |
| Cal has the same team. The seed is 2. | Parasect uses Tackle. |
| Cal has two Parasect with Tackle. The seed is 1. | The first Parasect stays in battle. |

The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/ai/switch.asm#L48-L65) reads the types from `wBaseType` after a call to `GetAbility`.
[GetAbility](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/pokemon.asm#L240-L284) keeps the previous base data.
The score can use the wrong types for a reserve.

**Local check**

A test build of [8d20fd09][game-8d20fd09] used `GetBaseData` for the species and form of each candidate.
All 41 selected AI tests for switches, moves, and status passed on that build.

## Maximum HP in the catch rate

The [capture tests](../tests/battles/capture/rate.rs) use a Poké Ball on a healthy level 100 target with 1 HP.
[Snorlax](https://www.polisheddex.app/pokemon/snorlax) has a base catch rate of 25.
[Blissey](https://www.polisheddex.app/pokemon/blissey) has a base catch rate of 30.
For these tests, the [formula](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L1-L8) is `floor((3 × maximum HP − 2) × base rate / (3 × maximum HP))`.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Snorlax has 461 maximum HP. | The rate is 24. | The rate is 25. | [18e2f134][game-18e2f134] <!-- test capture::rate::one_hp_with_an_odd_maximum_above_255_stays_below_the_base_rate --> <!-- observed Some(25), expected Some(24) --> |
| Snorlax has 461 maximum HP. The four rolls are 0, 0, 0, and 164. | The fourth check fails at the limit of 164. The battle continues. | The limit is 165. The game catches Snorlax. | [18e2f134][game-18e2f134] <!-- test capture::rate::odd_maximum_rejects_the_first_bad_shake --> <!-- observed Caught, expected InProgress --> |
| Blissey has 651 maximum HP. | The rate is 29. | The rate is 30. | [18e2f134][game-18e2f134] <!-- test capture::rate::one_hp_with_a_maximum_of_651_uses_the_full_divisor --> <!-- observed Some(30), expected Some(29) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Snorlax has 462 maximum HP. The last roll is 164. | The rate is 24. Snorlax escapes from the ball. |
| Snorlax has 461 or 462 maximum HP. The last roll is 163. | The game catches Snorlax. |
| Blissey has 652 maximum HP. | The rate is 29. |
| Snorlax has 235 maximum HP. | The rate is 24. |

The [division step](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L86-L111) reduces the maximum HP to one byte before division.
For 461 HP, it uses 230 as half of 461.
For 651 HP, it uses 162 as one quarter of 651.

A separate test build used the full maximum HP for division.
It kept the result in the same memory location as the original divider.
All 68 rate, shake, and critical capture checks in that comparison passed.
The reference game has no change.

## Critical capture at the rate limit

The [critical capture tests](../tests/battles/capture/critical.rs) use an Ultra Ball and a level 50 Magikarp with 95 maximum HP.
The player has 31 species in the Pokédex and has no Catch Charm.
The [game multiplier](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L127-L185) gives a critical capture limit of `floor(255 / 12) = 21`.
A roll must be less than this limit.
In all these tests, the game catches Magikarp without a random shake check.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Magikarp has 68 HP. The final catch rate is 255. | The critical capture limit is 21. | The critical capture limit is 22. | [18e2f134][game-18e2f134] <!-- test capture::critical::the_limit_above_the_rate_cap_stays_at_21 --> <!-- observed 22, expected 21 --> |
| Magikarp has 68 HP. The critical capture roll is 21. | The game selects a normal capture. | The game selects a critical capture. | [18e2f134][game-18e2f134] <!-- test capture::critical::roll_21_is_not_critical_at_68_hp --> <!-- observed assertion failed: !c.critical --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Magikarp has 71 HP. | The final catch rate is 255. The critical capture limit is 21. |
| Magikarp has 69 HP. The critical capture roll is 21. | The game selects a normal capture. |
| Magikarp has 68 or 71 HP. | The game skips all random shake checks. |

At 68 HP, the calculation gives 266 before the limit of 255.
The [critical capture routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/poke_balls.asm#L127-L137) puts the final rate three bytes after the start of the input for multiplication.
The previous result stays in that input.

A separate test build put the final rate in `hMultiplicand` before the critical capture check.
All 46 critical capture and shake checks passed in that build.
The reference game has no change.

## Toxic Spikes and grounded members

A grounded Poison type must remove [Toxic Spikes](https://wiki.pokemonwiki.com/wiki/どくびし_%28場の状態%29), even with [Heavy Boots](https://wiki.pokemonwiki.com/wiki/あつぞこブーツ).
One layer gives poison. Two layers give bad poison.
The [boots tests](../tests/battles/hazards/boots.rs) check removal before the next switch.
The [Safeguard tests](../tests/battles/screens/indirect.rs) check that the layers stay on the field.
A healthy member alone cannot show that the protection worked.

The [type check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/battle.asm#L551-L586) sets the zero flag for a Poison type.
The [entry routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3401-L3427) returns on that flag.
For other grounded types, it clears the layers before the [poison check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3453-L3469).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Bulbasaur with Heavy Boots. One layer. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::boots::a_grounded_poison_type_with_boots_removes_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Bulbasaur with Heavy Boots. Two layers. | No layers remain. | Both layers remain. | [18e2f134][game-18e2f134] <!-- test hazards::boots::a_poison_type_with_boots_removes_both_layers --> <!-- observed 2, expected 0 --> |
| Bulbasaur with Heavy Boots. Check the field before Magikarp returns. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::boots::the_next_member_stays_healthy_after_absorption_with_boots --> <!-- observed 1, expected 0 --> |
| Bulbasaur without Heavy Boots. One layer. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::boots::a_grounded_poison_type_without_boots_removes_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Bulbasaur without Heavy Boots. Two layers. | No layers remain. | Both layers remain. | [18e2f134][game-18e2f134] <!-- test hazards::boots::a_poison_type_without_boots_removes_both_layers --> <!-- observed 2, expected 0 --> |
| Bulbasaur without Heavy Boots. Check the field before Magikarp returns. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::boots::the_next_member_stays_healthy_after_absorption_without_boots --> <!-- observed 1, expected 0 --> |
| Eevee has Heavy Boots. | One layer remains. | No layers remain. | [18e2f134][game-18e2f134] <!-- test hazards::boots::a_non_poison_type_with_boots_leaves_the_layer --> <!-- observed 0, expected 1 --> |
| Magikarp returns after Bulbasaur with Air Balloon. | Magikarp gets poison. | Magikarp stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::boots::the_next_member_is_poisoned_if_the_layer_stays --> <!-- observed Healthy, expected Poison --> |
| Koffing has Stench. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::grounded::a_poison_type_without_levitate_absorbs_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Koffing has Levitate and Iron Ball. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::grounded::an_iron_ball_grounds_a_poison_type_with_levitate --> <!-- observed 1, expected 0 --> |
| Koffing enters both hazards. Check Toxic Spikes first. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::grounded::absorption_leaves_ordinary_spikes_on_the_field --> <!-- observed 1, expected 0 --> |
| Steelix enters the battle. | One layer remains. | No layers remain. | [18e2f134][game-18e2f134] <!-- test hazards::grounded::a_steel_type_leaves_toxic_spikes_on_the_field --> <!-- observed 0, expected 1 --> |
| Pidgey has Iron Ball. | Pidgey gets poison. | Pidgey stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::grounded::an_iron_ball_exposes_a_flying_type_to_toxic_spikes --> <!-- observed Healthy, expected Poison --> |
| Eevee has no Air Balloon. | Eevee gets poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::grounded::toxic_spikes_poison_the_same_member_without_a_balloon --> <!-- observed Healthy, expected Poison --> |
| Mold Breaker and Roar force in Koffing with Levitate. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test hazards::mold_breaker::mold_breaker_roar_permits_absorption_despite_levitate --> <!-- observed 1, expected 0 --> |
| Pineco sets one layer. Eevee has no boots. | Eevee gets poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test items::heavy_boots::toxic_spikes_poison_a_target_without_boots --> <!-- observed Healthy, expected Poison --> |
| Tentacool sets one layer. Bulbasaur enters. | No layers remain. | One layer remains. | [18e2f134][game-18e2f134] <!-- test moves::toxic_spikes::grounded_poison_type_absorbs_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Tentacool sets one layer. Eevee enters. | Eevee gets poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test moves::toxic_spikes::one_toxic_spikes_layer_poisons --> <!-- observed Healthy, expected Poison --> |
| Tentacool sets two layers. Eevee enters. | Eevee gets bad poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test moves::toxic_spikes::two_toxic_spikes_layers_badly_poison --> <!-- observed Healthy, expected Toxic --> |
| Player. Safeguard protects Eevee. Check the single layer. | One layer remains. | No layers remain. | [18e2f134][game-18e2f134] <!-- test screens::indirect::player_safeguard_stops_one_layer_of_toxic_spikes --> <!-- observed 0, expected 1 --> |
| Player. Safeguard protects Eevee. Check both layers. | Both layers remain. | No layers remain. | [18e2f134][game-18e2f134] <!-- test screens::indirect::player_safeguard_stops_two_layers_of_toxic_spikes --> <!-- observed 0, expected 2 --> |
| Player. One layer without Safeguard. | Eevee gets poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test screens::indirect::player_one_layer_can_poison_the_reserve --> <!-- observed Healthy, expected Poison --> |
| Player. Two layers without Safeguard. | Eevee gets bad poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test screens::indirect::player_two_layers_can_badly_poison_the_reserve --> <!-- observed Healthy, expected Toxic --> |
| Opponent. Safeguard protects Eevee. Check the single layer. | One layer remains. | No layers remain. | [18e2f134][game-18e2f134] <!-- test screens::indirect::opponent_safeguard_stops_one_layer_of_toxic_spikes --> <!-- observed 0, expected 1 --> |
| Opponent. Safeguard protects Eevee. Check both layers. | Both layers remain. | No layers remain. | [18e2f134][game-18e2f134] <!-- test screens::indirect::opponent_safeguard_stops_two_layers_of_toxic_spikes --> <!-- observed 0, expected 2 --> |
| Opponent. One layer without Safeguard. | Eevee gets poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test screens::indirect::opponent_one_layer_can_poison_the_reserve --> <!-- observed Healthy, expected Poison --> |
| Opponent. Two layers without Safeguard. | Eevee gets bad poison. | Eevee stays healthy. | [18e2f134][game-18e2f134] <!-- test screens::indirect::opponent_two_layers_can_badly_poison_the_reserve --> <!-- observed Healthy, expected Toxic --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Bulbasaur has Air Balloon. Zubat has Heavy Boots. | Each test leaves one layer. |
| Koffing has Levitate. Gyarados has Moxie and uses Roar. | One layer remains. |
| Ordinary Spikes and Toxic Spikes are present. | Bulbasaur loses one eighth of its HP without boots. It loses 0 HP with boots. |

**Earlier games.** On [8d20fd09][game-8d20fd09] and [d3ee73c3](https://github.com/Rangi42/polishedcrystal/commit/d3ee73c334fb24dc7733f87a998be1ebab8b4880), 24 of these 27 tests passed.
Only the three checks for removal with Heavy Boots failed.
On the next commit, [b6744ac4](https://github.com/Rangi42/polishedcrystal/commit/b6744ac49636413249c18bd546261e1b503e4f0c), all 27 tests failed.
The results on that commit match the **Actual** column of the failure table.

**Comparison build.** I changed only `ret z` to `ret nz` in the removal routine on a copy of [18e2f134][game-18e2f134].
All 27 checks in this table passed.
See also [grounded members](../tests/battles/hazards/grounded.rs), [Mold Breaker](../tests/battles/hazards/mold_breaker.rs), [Heavy Boots](../tests/battles/items/heavy_boots.rs), and [Toxic Spikes](../tests/battles/moves/toxic_spikes.rs).

## Synchronize and Toxic Spikes

The [tests](../tests/battles/hazards/synchronize.rs) check the status of Abra first.
[Synchronize](https://wiki.pokemonwiki.com/wiki/シンクロ) must leave Eevee healthy when Toxic Spikes cause poison, even after Roar.
On the reference game, [the layers disappear](#toxic-spikes-and-grounded-members) too soon.
The six tests that check Eevee stop at the check for Abra.
A healthy Eevee does not show that Synchronize works.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| One layer. Check Abra on entry. | Abra gets poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::one_layer_poisons_the_new_member --> <!-- observed Healthy, expected Poison --> |
| Two layers. Check Abra on entry. | Abra gets bad poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::two_layers_badly_poison_the_new_member --> <!-- observed Healthy, expected Toxic --> |
| One layer. Synchronize. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::one_layer_does_not_poison_the_opposing_lead --> <!-- observed Healthy, expected Poison --> |
| One layer. Magic Guard. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::one_layer_without_synchronize_leaves_the_opposing_lead_healthy --> <!-- observed Healthy, expected Poison --> |
| Two layers. Synchronize. Check Abra before Eevee. | Abra gets bad poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::two_layers_do_not_return_bad_poison --> <!-- observed Healthy, expected Toxic --> |
| Two layers. Magic Guard. Check Abra before Eevee. | Abra gets bad poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::two_layers_without_synchronize_leave_the_opposing_lead_healthy --> <!-- observed Healthy, expected Toxic --> |
| Roar. Synchronize. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::a_forced_switch_does_not_poison_the_roar_user --> <!-- observed Healthy, expected Poison --> |
| Roar. Magic Guard. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [18e2f134][game-18e2f134] <!-- test hazards::synchronize::a_forced_switch_without_synchronize_leaves_the_roar_user_healthy --> <!-- observed Healthy, expected Poison --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Machop uses Toxic on Abra with Synchronize. | Machop gets bad poison. |
| Machop uses Toxic on Abra with Magic Guard. | Machop stays healthy. |

**Earlier games.** On [8d20fd09][game-8d20fd09] and [d3ee73c3](https://github.com/Rangi42/polishedcrystal/commit/d3ee73c334fb24dc7733f87a998be1ebab8b4880), Abra got the expected status in all eight tests.
In three tests, Synchronize also gave Eevee a status condition. The other five tests passed.
On the next commit, [b6744ac4](https://github.com/Rangi42/polishedcrystal/commit/b6744ac49636413249c18bd546261e1b503e4f0c), all eight tests failed at the check for Abra.

**Comparison build.** A copy of [18e2f134][game-18e2f134] with only the type check corrected gave Abra the expected status.
All three checks with Magic Guard then passed.
With Synchronize, Eevee got poison from one layer and after Roar.
Eevee got bad poison from two layers.
The expected result in all three cases was a healthy Eevee.
See the [status routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3492-L3503).

## Sheer Force and Rapid Spin

The [tests](../tests/battles/hazards/rapid_spin.rs) use Feraligatr with Sheer Force.
The tests use the generation IX rule in the [Japanese article on Rapid Spin](https://wiki.pokemonwiki.com/wiki/こうそくスピン).
Sheer Force prevents both the Speed increase and removal in generation IX.
The article permits removal in generation VIII.
The reference game follows that generation VIII rule.
Confirm which rule applies to Polished Crystal.

[Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Rapid_Spin_(move)#Generation_VIII) gives a different rule for generation VIII.
In a separate [simulator test](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3), Spikes stayed in generations VIII and IX with Sheer Force.
With Torrent, Rapid Spin removed Spikes in both generations.
In generation VII, both abilities permitted removal.

The [move script](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L1838-L1860) has separate commands for Speed and removal.
The [removal command](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/rapid_spin.asm#L1-L45) has no check for Sheer Force.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Feraligatr hits with Rapid Spin after Spikes. | 1 layer remains. | 0 layers remain. | [18e2f134][game-18e2f134] <!-- test hazards::rapid_spin::sheer_force_leaves_spikes_on_the_field --> <!-- observed 0, expected 1 --> |
| Feraligatr hits with Rapid Spin after Toxic Spikes. | 1 layer remains. | 0 layers remain. | [18e2f134][game-18e2f134] <!-- test hazards::rapid_spin::sheer_force_leaves_toxic_spikes_on_the_field --> <!-- observed 0, expected 1 --> |
| Feraligatr hits with Rapid Spin after Leech Seed. | Leech Seed stays active. | Leech Seed ends. | [18e2f134][game-18e2f134] <!-- test hazards::rapid_spin::sheer_force_keeps_leech_seed_active --> <!-- observed Leech Seed ended after Rapid Spin with Sheer Force --> |
| Feraligatr hits with Rapid Spin after Wrap. | Wrap stays active. | Wrap ends. | [18e2f134][game-18e2f134] <!-- test hazards::rapid_spin::sheer_force_keeps_wrap_active --> <!-- observed Wrap ended after Rapid Spin with Sheer Force --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Feraligatr has Torrent in the same four cases. | Rapid Spin removes each effect. |
| Feraligatr has Sheer Force and hits with Rapid Spin. | The Speed stage stays at 0. |
| Feraligatr has Torrent and hits with Rapid Spin. | The Speed stage increases to +1. |
| The target uses Protect. | Toxic Spikes stay on the field. The Speed stage stays at 0. |

A separate local build skipped the removal command when the user had Sheer Force.
All 16 [Rapid Spin checks](../tests/battles/hazards/rapid_spin.rs) passed on that build.
The reference game has no such change.

## Magic Guard and binding moves

The [tests](../tests/battles/end_turn/trapping.rs) use Grip Claw.
[Magic Guard](https://wiki.pokemonwiki.com/wiki/マジックガード) prevents damage from the trap.
The [binding period](https://wiki.pokemonwiki.com/wiki/バインド) must still end after seven damage turns and a release check.
The game stops before any check in this table can finish.

The [binding routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L689-L710) saves DE on the stack.
The [damage check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L500-L505) sets the zero flag for Magic Guard.
The return at line 708 takes the saved value of DE as the return address.
The emulator reports a CPU fault.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Wrap. Check the timer. | The counter decreases from 8 to 7. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::wrap_counts_down_with_magic_guard --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Wrap. Check HP after the hit. | Clefairy loses 0 additional HP. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::magic_guard_prevents_wrap_residual_damage --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Fire Spin. Check the timer. | The counter decreases from 8 to 7. | The game stops on turn 1 at `cdc2`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::fire_spin_counts_down_with_magic_guard --> <!-- observed emulator stopped (Fault) at PC=cdc2 SP=c0f4 --> |
| Fire Spin. Check HP after the hit. | Clefairy loses 0 additional HP. | The game stops on turn 1 at `cdc2`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::magic_guard_prevents_fire_spin_residual_damage --> <!-- observed emulator stopped (Fault) at PC=cdc2 SP=c0f4 --> |
| Whirlpool. Check the timer. | The counter decreases from 8 to 7. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::whirlpool_counts_down_with_magic_guard --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Whirlpool. Check HP after the hit. | Clefairy loses 0 additional HP. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::magic_guard_prevents_whirlpool_residual_damage --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Wrap. Check a switch after turn 6. | The trap blocks the switch. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::magic_guard_cannot_switch_after_six_turns --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Wrap. Check a switch after turn 7. | The trap blocks the switch. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::magic_guard_cannot_switch_after_seven_turns --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Wrap. Check a switch after turn 8. | Clefairy can switch. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::magic_guard_can_switch_after_eight_turns --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Wrap. Check the message on turn 8. | The game shows the release message. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::magic_guard_gets_a_release_message --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Wrap. Select Protect on turn 2. | Clefairy loses 0 HP from the trap. | The game stops on turn 1 at `cdc2`. | [18e2f134][game-18e2f134] <!-- test protection::residual::wrap::magic_guard_prevents_damage_during_protect --> <!-- observed emulator stopped (Fault) at PC=cdc2 SP=c0f4 --> |
| Wrap. Select Endure on turn 2. | Clefairy loses 0 HP from the trap. | The game stops on turn 1 at `cdc2`. | [18e2f134][game-18e2f134] <!-- test protection::residual::wrap::magic_guard_prevents_damage_during_endure --> <!-- observed emulator stopped (Fault) at PC=cdc2 SP=c0f4 --> |
| Fire Spin. Select Protect on turn 2. | Clefairy loses 0 HP from the trap. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test protection::residual::fire_spin::magic_guard_prevents_damage_during_protect --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |
| Fire Spin. Select Endure on turn 2. | Clefairy loses 0 HP from the trap. | The game stops on turn 1 at `ce19`. | [18e2f134][game-18e2f134] <!-- test protection::residual::fire_spin::magic_guard_prevents_damage_during_endure --> <!-- observed emulator stopped (Fault) at PC=ce19 SP=c0f4 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. | All three counters decrease from 8 to 7. |
| Wrap with Cute Charm after turn 6 and turn 7. | The trap blocks both switches. |
| Wrap with Cute Charm after turn 8. | The game shows the release message. Clefairy can switch. |

**Earlier games.** The initial Grip Claw counter was 7 on [8d20fd09][game-8d20fd09].
For the next comparison, I used the [earlier tests](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/tests/battles/end_turn/trapping.rs) for that counter.
On [9df1a52c](https://github.com/Rangi42/polishedcrystal/commit/9df1a52c922edb275497112a6d34238ff164710b), Magic Guard prevented HP loss after Wrap and Fire Spin. The counter did not decrease.
On the next commit, [f1db0a35](https://github.com/Rangi42/polishedcrystal/commit/f1db0a35d58175af6139f563190602a0624dd8cd), both HP checks and both counter checks stopped with a CPU fault at `ce19`.
The four [tests with Protect or Endure](../tests/battles/protection/residual.rs) on the reference game stop before turn 2.

**Comparison build.** A copy of [18e2f134][game-18e2f134] restored DE before the early return.
The ten initial tests passed.
This change alone did not correct the [damage amounts](#binding-damage).
A copy with both changes passed all 40 [checks for indirect damage](../tests/battles/protection/residual.rs).

## Binding damage

The table gives the HP loss from [binding](https://wiki.pokemonwiki.com/wiki/バインド). It excludes the direct hit.
Each turn costs one eighth of the maximum HP.
[Binding Band](https://wiki.pokemonwiki.com/wiki/しめつけバンド) changes this amount to one sixth.
The [item tests](../tests/battles/items/binding_band.rs) use Snorlax with 235 maximum HP.
Only bit 3 differs between 208 HP and 216 HP.
The [duration tests](../tests/battles/end_turn/trap_damage.rs) count the turns independently of the damage amount.

The [damage check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L500-L505) calls [HasUserFainted](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/battle.asm#L625-L642).
HL then points to the low byte of the current HP.
The [binding routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L706-L735) reads bit 3 at that address.
It must read bit 3 of the binding counter.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Snorlax has 208 HP. The attacker has Binding Band. | 39 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test items::binding_band::player_with_the_band_at_208_hp --> <!-- observed 29, expected 39 --> |
| Player. Snorlax has 216 HP. The attacker has no item. | 29 HP | 39 HP | [18e2f134][game-18e2f134] <!-- test items::binding_band::player_without_the_band_at_216_hp --> <!-- observed 39, expected 29 --> |
| Opponent. Snorlax has 208 HP. The attacker has Binding Band. | 39 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test items::binding_band::opponent_with_the_band_at_208_hp --> <!-- observed 29, expected 39 --> |
| Opponent. Snorlax has 216 HP. The attacker has no item. | 29 HP | 39 HP | [18e2f134][game-18e2f134] <!-- test items::binding_band::opponent_without_the_band_at_216_hp --> <!-- observed 39, expected 29 --> |
| Wrap. Clefairy uses Protect on turn 2. | 18 HP | 24 HP | [18e2f134][game-18e2f134] <!-- test protection::residual::wrap::protect_permits_damage --> <!-- observed 24, expected 18 --> |
| Wrap. Clefairy uses Endure on turn 2. | 18 HP | 24 HP | [18e2f134][game-18e2f134] <!-- test protection::residual::wrap::endure_permits_damage --> <!-- observed 24, expected 18 --> |
| Fire Spin. Clefairy uses Protect on turn 2. | 18 HP | 24 HP | [18e2f134][game-18e2f134] <!-- test protection::residual::fire_spin::protect_permits_damage --> <!-- observed 24, expected 18 --> |
| Fire Spin. Clefairy uses Endure on turn 2. | 18 HP | 24 HP | [18e2f134][game-18e2f134] <!-- test protection::residual::fire_spin::endure_permits_damage --> <!-- observed 24, expected 18 --> |
| Wrap with Binding Band. Check the first turn. | 39 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test items::binding_band::wrap_removes_a_sixth_each_turn --> <!-- observed 29, expected 39 --> |
| Whirlpool against Clefairy with Cute Charm. | 18 HP | 24 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trapping::cute_charm_permits_whirlpool_residual_damage --> <!-- observed 24, expected 18 --> |
| Player. Wrap against Mew. Check turn 2 after Splash. | 21 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test switches::binding::player_wrap_still_damages_the_target_after_splash --> <!-- observed 29, expected 21 --> |
| Opponent. Wrap against Mew. Check turn 2 after Splash. | 21 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test switches::binding::opponent_wrap_still_damages_the_target_after_splash --> <!-- observed 29, expected 21 --> |
| Fire Spin against Eevee. Check the first turn. | 16 HP | 21 HP | [18e2f134][game-18e2f134] <!-- test moves::fire_spin::takes_one_eighth_of_max_hp_after_the_hit --> <!-- observed 21, expected 16 --> |
| Player. Fire Spin against Mew. Check turn 2 after Splash. | 21 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test switches::binding::player_fire_spin_still_damages_the_target_after_splash --> <!-- observed 29, expected 21 --> |
| Opponent. Fire Spin against Mew. Check turn 2 after Splash. | 21 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test switches::binding::opponent_fire_spin_still_damages_the_target_after_splash --> <!-- observed 29, expected 21 --> |
| Whirlpool against Eevee. Check the first turn. | 16 HP | 21 HP | [18e2f134][game-18e2f134] <!-- test moves::whirlpool::takes_one_eighth_of_max_hp_after_the_hit --> <!-- observed 21, expected 16 --> |
| Player. Whirlpool against Mew. Check turn 2 after Splash. | 21 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test switches::binding::player_whirlpool_still_damages_the_target_after_splash --> <!-- observed 29, expected 21 --> |
| Opponent. Whirlpool against Mew. Check turn 2 after Splash. | 21 HP | 29 HP | [18e2f134][game-18e2f134] <!-- test switches::binding::opponent_whirlpool_still_damages_the_target_after_splash --> <!-- observed 29, expected 21 --> |
| Wrap without Grip Claw. Total after 3 of 4 turns. | 87 HP | 97 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::wrap_without_grip_claw_through_turn_3_of_4 --> <!-- observed 97, expected 87 --> |
| Wrap without Grip Claw. Total after all 4 turns. | 116 HP | 136 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::wrap_without_grip_claw_damages_for_4_turns --> <!-- observed 136, expected 116 --> |
| Wrap without Grip Claw. Total after 4 of 5 turns. | 116 HP | 136 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::wrap_without_grip_claw_through_turn_4_of_5 --> <!-- observed 136, expected 116 --> |
| Wrap without Grip Claw. Total after all 5 turns. | 145 HP | 165 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::wrap_without_grip_claw_damages_for_5_turns --> <!-- observed 165, expected 145 --> |
| Wrap with Grip Claw. Total after 6 of 7 turns. | 174 HP | 194 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::wrap_with_grip_claw_through_turn_6_of_7 --> <!-- observed 194, expected 174 --> |
| Wrap with Grip Claw. Total after all 7 turns. | 203 HP | 223 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::wrap_with_grip_claw_damages_for_7_turns --> <!-- observed 223, expected 203 --> |
| Fire Spin without Grip Claw. Total after 3 of 4 turns. | 87 HP | 97 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::fire_spin_without_grip_claw_through_turn_3_of_4 --> <!-- observed 97, expected 87 --> |
| Fire Spin without Grip Claw. Total after all 4 turns. | 116 HP | 136 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::fire_spin_without_grip_claw_damages_for_4_turns --> <!-- observed 136, expected 116 --> |
| Fire Spin without Grip Claw. Total after 4 of 5 turns. | 116 HP | 136 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::fire_spin_without_grip_claw_through_turn_4_of_5 --> <!-- observed 136, expected 116 --> |
| Fire Spin without Grip Claw. Total after all 5 turns. | 145 HP | 165 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::fire_spin_without_grip_claw_damages_for_5_turns --> <!-- observed 165, expected 145 --> |
| Fire Spin with Grip Claw. Total after 6 of 7 turns. | 174 HP | 194 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::fire_spin_with_grip_claw_through_turn_6_of_7 --> <!-- observed 194, expected 174 --> |
| Fire Spin with Grip Claw. Total after all 7 turns. | 203 HP | 223 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::fire_spin_with_grip_claw_damages_for_7_turns --> <!-- observed 223, expected 203 --> |
| Whirlpool without Grip Claw. Total after 3 of 4 turns. | 87 HP | 97 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::whirlpool_without_grip_claw_through_turn_3_of_4 --> <!-- observed 97, expected 87 --> |
| Whirlpool without Grip Claw. Total after all 4 turns. | 116 HP | 126 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::whirlpool_without_grip_claw_damages_for_4_turns --> <!-- observed 126, expected 116 --> |
| Whirlpool without Grip Claw. Total after 4 of 5 turns. | 116 HP | 126 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::whirlpool_without_grip_claw_through_turn_4_of_5 --> <!-- observed 126, expected 116 --> |
| Whirlpool without Grip Claw. Total after all 5 turns. | 145 HP | 165 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::whirlpool_without_grip_claw_damages_for_5_turns --> <!-- observed 165, expected 145 --> |
| Whirlpool with Grip Claw. Total after 6 of 7 turns. | 174 HP | 194 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::whirlpool_with_grip_claw_through_turn_6_of_7 --> <!-- observed 194, expected 174 --> |
| Whirlpool with Grip Claw. Total after all 7 turns. | 203 HP | 223 HP | [18e2f134][game-18e2f134] <!-- test end_turn::trap_damage::whirlpool_with_grip_claw_damages_for_7_turns --> <!-- observed 223, expected 203 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Snorlax has 208 HP. The attacker has no item. | Snorlax loses 29 HP on each side. |
| Snorlax has 216 HP. The attacker has Binding Band. | Snorlax loses 39 HP on each side. |
| Check the duration for each of the three moves. | The trap causes damage on four or five turns. Grip Claw gives seven turns. |
| Check the next turn after the last damage. | The game releases the target and removes 0 HP. |

**Earlier games.** All 11 Binding Band tests passed on [8d20fd09][game-8d20fd09] and [9df1a52c](https://github.com/Rangi42/polishedcrystal/commit/9df1a52c922edb275497112a6d34238ff164710b).
On the next commit, [f1db0a35](https://github.com/Rangi42/polishedcrystal/commit/f1db0a35d58175af6139f563190602a0624dd8cd), five of these tests failed.
With the band on the attacker, Snorlax at 208 HP lost 29 HP. The expected loss was 39 HP.
Without the band on the attacker, Snorlax at 216 HP lost 39 HP. The expected loss was 29 HP.
Both differences occurred on each side of the battle.
The fifth failure was the check for one sixth of the maximum HP with Wrap.

**Comparison build.** A separate copy of [18e2f134][game-18e2f134] restored HL after the damage check.
It also restored DE for the [Magic Guard return](#magic-guard-and-binding-moves).
All 36 checks in this table passed.
The separate [Baton Pass failures](#binding-after-the-target-uses-baton-pass) remained.

## Two item messages before a move

In the [message tests](../tests/battles/order/announcements.rs), both items activate.
Eevee uses Quick Attack. The faster Jolteon uses Splash.
[Quick Claw](https://wiki.pokemonwiki.com/wiki/せんせいのツメ) and [Custap Berry](https://wiki.pokemonwiki.com/wiki/イバンのみ) must have the same message order as the moves when priority differs.
The game correctly lets Eevee move first in all four cases.
Only the order of the messages is wrong.

The game [checks the items](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/battle.asm#L693-L705) in Speed order.
It [shows each message](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/battle.asm#L763-L786) before it [compares move priority](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L328-L345).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Eevee holds Quick Claw. Jolteon holds Custap Berry. | Quick Claw first | Custap Berry first | [18e2f134][game-18e2f134] <!-- test order::announcements::player_quick_claw_must_announce_before_the_faster_foe_on_quick_attack --> <!-- observed [Opponent, Player], expected [Player, Opponent] --> |
| Player. Eevee holds Custap Berry. Jolteon holds Quick Claw. | Custap Berry first | Quick Claw first | [18e2f134][game-18e2f134] <!-- test order::announcements::player_custap_berry_must_announce_before_the_faster_foe_on_quick_attack --> <!-- observed [Opponent, Player], expected [Player, Opponent] --> |
| Opponent. Eevee holds Quick Claw. Jolteon holds Custap Berry. | Quick Claw first | Custap Berry first | [18e2f134][game-18e2f134] <!-- test order::announcements::opponent_quick_claw_must_announce_before_the_faster_foe_on_quick_attack --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |
| Opponent. Eevee holds Custap Berry. Jolteon holds Quick Claw. | Custap Berry first | Quick Claw first | [18e2f134][game-18e2f134] <!-- test order::announcements::opponent_custap_berry_must_announce_before_the_faster_foe_on_quick_attack --> <!-- observed [Player, Opponent], expected [Opponent, Player] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Only one item activates. | The message says that the item let its holder move faster. Quick Attack keeps its priority. |
| Both holders use Splash. | Jolteon has the first message and the first move. |
| Jolteon uses Quick Attack. Eevee uses Splash. | Jolteon has the first message and the first move. |

## Sunlight and move accuracy

The [weather tests](../tests/battles/accuracy/weather.rs) use [Dragonite](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/pokemon/evos_attacks.asm#L3240-L3262) with Sunny Day.
Golduck has Damp.
[Thunder](https://bulbapedia.bulbagarden.net/wiki/Thunder_(move)#Effect) and [Hurricane](https://bulbapedia.bulbagarden.net/wiki/Hurricane_(move)#Effect) have a base accuracy of 50 in sunlight.
The tests with [Mega Sol](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/CHANGELOG.md#L104) give the same moves to Meganium to check the ability.
These tests do not check which moves Meganium can learn.

The [Thunder sequence](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L2025-L2042) checks the hit before it changes the accuracy.
[Hurricane](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/moves.asm#L307) uses a different sequence.
The [common weather check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2270-L2292) has no adjustment for sunlight.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Thunder with Sunny Day. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::thunder_misses_on_50_in_sunlight --> <!-- observed 70, expected 50 --> |
| Thunder with Sunny Day and an accuracy stage of −1. | Roll 37 misses. The limit is 37. | Roll 37 hits. The limit is 52. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::thunder_uses_the_accuracy_drop_in_sunlight --> <!-- observed 52, expected 37 --> |
| Thunder with Mega Sol in clear weather. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::thunder_uses_the_sun_limit_with_mega_sol --> <!-- observed 70, expected 50 --> |
| Thunder with Mega Sol in rain. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::thunder_mega_sol_replaces_the_rain_bonus --> <!-- observed 70, expected 50 --> |
| Hurricane with Sunny Day. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::hurricane_misses_on_50_in_sunlight --> <!-- observed 70, expected 50 --> |
| Hurricane with Sunny Day and an accuracy stage of −1. | Roll 37 misses. The limit is 37. | Roll 37 hits. The limit is 52. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::hurricane_uses_the_accuracy_drop_in_sunlight --> <!-- observed 52, expected 37 --> |
| Hurricane with Mega Sol in clear weather. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::hurricane_uses_the_sun_limit_with_mega_sol --> <!-- observed 70, expected 50 --> |
| Hurricane with Mega Sol in rain. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [18e2f134][game-18e2f134] <!-- test accuracy::weather::hurricane_mega_sol_replaces_the_rain_bonus --> <!-- observed 70, expected 50 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Dragonite uses either move in sunlight. | Roll 49 hits. |
| Dragonite uses either move in clear weather. | Roll 69 hits. Roll 70 misses. |
| Dragonite uses either move in rain at accuracy stage −6. | The move hits without an accuracy check. |
| Golduck has Cloud Nine in rain. | Roll 69 hits. Roll 70 misses. |
| Golduck has Cloud Nine in sunlight. | The limit is 70. Roll 69 hits. |
| Dragonite uses Blizzard in sunlight. | The limit is 70. Roll 69 hits. |
| Meganium has Overgrow. | The limit is 70 in clear weather. The game skips the check in rain. |

A separate test build set the base accuracy to 50 before the hit check in sunlight.
All 41 weather accuracy checks passed in that build.

## Roar with No Guard

The [tests](../tests/battles/protection/roar.rs) check the state of the target before Roar.
[No Guard](https://wiki.pokemonwiki.com/wiki/ノーガード) on either member permits a hit during [Fly](https://wiki.pokemonwiki.com/wiki/そらをとぶ_%28状態変化%29) or [Dig](https://wiki.pokemonwiki.com/wiki/あなをほる_%28状態変化%29).
The [Roar script](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L1193-L1201) skips the usual [No Guard check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1977-L1987).
The [move routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/roar.asm#L1-L4) rejects a [hidden target](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L6464-L6468).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Charizard uses Fly. The Roar user has No Guard. | Magikarp enters from slot 2. | Charizard stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::player_no_guard_roar_hits_during_fly --> <!-- observed 1, expected 2 --> |
| Player. Charizard uses Dig. The Roar user has No Guard. | Magikarp enters from slot 2. | Charizard stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::player_no_guard_roar_hits_during_dig --> <!-- observed 1, expected 2 --> |
| Player. Machop uses Fly. The target has No Guard. | Magikarp enters from slot 2. | Machop stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::player_no_guard_target_takes_roar_during_fly --> <!-- observed 1, expected 2 --> |
| Player. Machop uses Dig. The target has No Guard. | Magikarp enters from slot 2. | Machop stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::player_no_guard_target_takes_roar_during_dig --> <!-- observed 1, expected 2 --> |
| Opponent. Charizard uses Fly. The Roar user has No Guard. | Magikarp enters from slot 2. | Charizard stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::opponent_no_guard_roar_hits_during_fly --> <!-- observed 1, expected 2 --> |
| Opponent. Charizard uses Dig. The Roar user has No Guard. | Magikarp enters from slot 2. | Charizard stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::opponent_no_guard_roar_hits_during_dig --> <!-- observed 1, expected 2 --> |
| Opponent. Machop uses Fly. The target has No Guard. | Magikarp enters from slot 2. | Machop stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::opponent_no_guard_target_takes_roar_during_fly --> <!-- observed 1, expected 2 --> |
| Opponent. Machop uses Dig. The target has No Guard. | Magikarp enters from slot 2. | Machop stays in slot 1. | [18e2f134][game-18e2f134] <!-- test protection::roar::opponent_no_guard_target_takes_roar_during_dig --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Neither member has No Guard. | Fly and Dig each prevent the forced switch. |
| The target uses Splash or Protect without Suction Cups. | Magikarp enters from slot 2. |
| The target has Suction Cups. | The target stays in battle with or without Protect. |

**Earlier games.** All eight No Guard tests in this table passed on [8d20fd09][game-8d20fd09] and [5ea56a42](https://github.com/Rangi42/polishedcrystal/commit/5ea56a421caaef2ec3cc0aeb96d1050f1aaad0c8).
On the next commit, [0836b538](https://github.com/Rangi42/polishedcrystal/commit/0836b538362a33a7cd089a6a2624bcb4fb1871af), all eight tests failed.
Both tests for Roar against Protect failed before this change. Both passed after it.
The other 28 controls passed on both consecutive commits.

**Comparison build.** I added a No Guard check for hidden targets to Roar on a copy of [18e2f134][game-18e2f134].
All 38 checks for Roar, No Guard, Soundproof, and Suction Cups in that run passed.

## Parental Bond after a substitute breaks

In these [tests](../tests/battles/hits/substitute.rs), Kangaskhan has [Parental Bond](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)#Effect).
The first strike breaks the substitute.
Seismic Toss and Night Shade must remove HP equal to the level of the user.
Super Fang must remove half the current HP.
The [substitute routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4748-L4780) clears the move effect.
The [second damage calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4522-L4549) then uses the power field, which is 1.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player uses Seismic Toss at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::parental_bond_reaches_the_holder_after_the_break --> <!-- observed 1, expected 50 --> |
| The opponent uses Seismic Toss at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::opponent_seismic_toss_reaches_the_holder_after_the_break --> <!-- observed 1, expected 50 --> |
| Seismic Toss at level 32 breaks the 32 HP substitute. | The second strike removes 32 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::seismic_toss_uses_its_level_after_an_exact_break --> <!-- observed 1, expected 32 --> |
| Seismic Toss at level 33 breaks the 32 HP substitute. | The second strike removes 33 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::seismic_toss_uses_its_level_one_above_the_break --> <!-- observed 1, expected 33 --> |
| The player uses Night Shade at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::night_shade_uses_its_level_after_a_break --> <!-- observed 1, expected 50 --> |
| The opponent uses Night Shade at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::opponent_night_shade_uses_its_level_after_a_break --> <!-- observed 1, expected 50 --> |
| The player uses Super Fang. Eevee has 98 HP. | The second strike removes 49 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::player_super_fang_halves_hp_after_the_break --> <!-- observed 1, expected 49 --> |
| The opponent uses Super Fang. Eevee has 98 HP. | The second strike removes 49 HP. | The second strike removes 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::opponent_super_fang_halves_hp_after_the_break --> <!-- observed 1, expected 49 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Eevee has no substitute. Kangaskhan uses Seismic Toss at level 32, 33, or 50. | The second strike removes 32, 33, or 50 HP, respectively. |
| Mew has no substitute. Kangaskhan uses Night Shade at level 50. | The second strike removes 50 HP. |
| Super Fang hits Eevee at 130 HP without a substitute. | The first strike removes 65 HP. The second strike removes 32 HP. |
| Dragon Rage breaks the substitute. | The second strike removes 40 HP. |
| Kangaskhan has Early Bird and uses Seismic Toss. | One strike breaks the substitute. Eevee loses no HP. |

In a separate build, the game kept the level calculation after a break.
All six level damage checks passed.
The missing strike on an intact substitute still failed.

## Parental Bond and an intact substitute

The [tests](../tests/battles/hits/substitute.rs) use Kangaskhan against Eevee.
[Parental Bond](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)#Effect) must give the move two strikes.
The [post-hit routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3236-L3248) returns if a substitute remains.
The game does not reach the [second strike check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3386-L3408).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Seismic Toss at level 31 hits the 32 HP substitute. | Two strikes break the substitute. Eevee keeps 98 HP. | One strike leaves the substitute at 1 HP. | [18e2f134][game-18e2f134] <!-- test hits::substitute::one_point_short_of_a_break_keeps_the_second_toss_on_the_substitute --> <!-- observed 1, expected 2 --> |
| The player uses Tackle at level 15. | Two strikes hit the substitute. | One strike hits the substitute. | [18e2f134][game-18e2f134] <!-- test hits::substitute::player_tackle_hits_an_intact_substitute_twice --> <!-- observed 1, expected 2 --> |
| The opponent uses Tackle at level 15. | Two strikes hit the substitute. | One strike hits the substitute. | [18e2f134][game-18e2f134] <!-- test hits::substitute::opponent_tackle_hits_an_intact_substitute_twice --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player or opponent uses Tackle without a substitute. | Tackle hits twice. |
| Double Kick breaks the substitute with the first strike. | The second strike removes HP from Eevee. |

A separate build continued to the Parental Bond check after a hit on a substitute.
It also kept the damage calculation for level damage and Super Fang after a break.
All 37 substitute checks and three Parental Bond count checks passed in that build.

## Berserk after the last hit

[Berserk](https://bulbapedia.bulbagarden.net/wiki/Berserk_(Ability)) uses the final HP after all hits and Berry effects of a multistrike move.
In these [tests](../tests/battles/hits/recovery.rs), half of the maximum HP of Galarian Moltres is 82 HP after rounding.
The Berry restores HP above this limit on the last hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Double Kick and Oran Berry, 76 to 86 HP | No change to Sp. Atk. | +1 stage | [18e2f134][game-18e2f134] <!-- test hits::recovery::double_kick_uses_hp_after_the_last_oran_berry --> <!-- observed 1, expected 0 --> |
| Double Kick and Sitrus Berry, 76 to 117 HP | No change to Sp. Atk. | +1 stage | [18e2f134][game-18e2f134] <!-- test hits::recovery::double_kick_uses_hp_after_the_last_sitrus_berry --> <!-- observed 1, expected 0 --> |
| Parental Bond, Dragon Rage, and Sitrus Berry, 82 to 123 HP | No change to Sp. Atk. | +1 stage | [18e2f134][game-18e2f134] <!-- test hits::recovery::sitrus_berry_on_hit_two_can_prevent_berserk --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Double Kick without a Berry | Moltres has 76 HP. Sp. Atk increases by one stage. |
| Sitrus Berry after the first kick | Moltres has 111 HP after both kicks. Sp. Atk does not change. |
| Sitrus Berry after Tackle | The single hit activates Berserk. Moltres has 112 HP after the Berry. |
| Sitrus Berry after the first hit of Dragon Rage | At 82 final HP, Sp. Atk increases once. At 83 final HP, it does not change. |

[The HP check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L1785-L1825) occurs before the game uses the Berry.
[The last hit](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L569-L586) uses the result of that check.
All 34 item tests in this group passed in a separate build with a final HP check.

## Effects after substitute damage

The [contact tests](../tests/battles/hits/contact.rs) and [item tests](../tests/battles/hits/shield.rs) use Seismic Toss or Night Shade.
The holder loses no HP when the substitute breaks.
The attack makes no [contact](https://bulbapedia.bulbagarden.net/wiki/Contact) with the holder.
An [Air Balloon](https://bulbapedia.bulbagarden.net/wiki/Air_Balloon) must pop even if the substitute stays in place.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Seismic Toss breaks the substitute in front of Iron Barbs. | Mew loses 0 HP. | Mew loses 21 HP. | [18e2f134][game-18e2f134] <!-- test hits::contact::a_broken_substitute_prevents_iron_barbs --> <!-- observed 21, expected 0 --> |
| Seismic Toss breaks the substitute in front of Rocky Helmet. | Mew loses 0 HP. | Mew loses 29 HP. | [18e2f134][game-18e2f134] <!-- test hits::contact::a_broken_substitute_prevents_rocky_helmet --> <!-- observed 29, expected 0 --> |
| Seismic Toss and Tangling Hair | No change to the Speed of Mew. | −1 stage | [18e2f134][game-18e2f134] <!-- test hits::shield::tangling_hair_stays_inactive_with_a_broken_substitute --> <!-- observed -1, expected 0 --> |
| Night Shade and Rattled | No change to the Speed of Magikarp. | +1 stage | [18e2f134][game-18e2f134] <!-- test hits::shield::rattled_stays_inactive_with_a_broken_substitute --> <!-- observed 1, expected 0 --> |
| Seismic Toss and Jaboca Berry | Mew loses 0 HP. | Mew loses 21 HP. | [18e2f134][game-18e2f134] <!-- test hits::shield::jaboca_stays_inactive_with_a_broken_substitute --> <!-- observed 21, expected 0 --> |
| Night Shade and Rowap Berry | Mew loses 0 HP. | Mew loses 21 HP. | [18e2f134][game-18e2f134] <!-- test hits::shield::rowap_stays_inactive_with_a_broken_substitute --> <!-- observed 21, expected 0 --> |
| Seismic Toss leaves 12 HP on the substitute. | The Air Balloon pops. | Eevee keeps the Air Balloon. | [18e2f134][game-18e2f134] <!-- test hits::shield::air_balloon_pops_with_an_intact_substitute --> <!-- observed AIR_BALLOON, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| A substitute stays in place after the hit. | Both Speed values stay the same. Mew loses no HP. The two Berries stay with their holders. |
| The same attacks hit the holders directly. | All six effects activate. Each Berry is consumed. |
| Seismic Toss breaks the substitute in front of Eevee. | The Air Balloon pops. |
| Earthquake misses the target with the Air Balloon. | The Air Balloon stays in place. |

[The game](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3236-L3273) checks for a substitute after damage.
In a separate build, the game used the target of each hit and kept the Air Balloon check.
All 56 tests in the two files passed in that build.

## Pressure and the entire field

[Pressure](https://bulbapedia.bulbagarden.net/wiki/Pressure_(Ability)#Effect) increases the cost of a move that targets the entire field.
The [tests](../tests/battles/locks/pressure.rs) use Eevee against Mewtwo.
Each move has two PP Ups.
The table gives the PP after one use.
The [game description](https://www.polisheddex.app/abilities/pressure) does not specify an exception for these moves.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Rain Dance from 7 PP | 5 PP | 6 PP | [18e2f134][game-18e2f134] <!-- test locks::pressure::rain_dance_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Sunny Day from 7 PP | 5 PP | 6 PP | [18e2f134][game-18e2f134] <!-- test locks::pressure::sunny_day_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Hail from 14 PP | 12 PP | 13 PP | [18e2f134][game-18e2f134] <!-- test locks::pressure::hail_costs_two_pp_against_pressure --> <!-- observed 13, expected 12 --> |
| Sandstorm from 14 PP | 12 PP | 13 PP | [18e2f134][game-18e2f134] <!-- test locks::pressure::sandstorm_costs_two_pp_against_pressure --> <!-- observed 13, expected 12 --> |
| Trick Room from 7 PP | 5 PP | 6 PP | [18e2f134][game-18e2f134] <!-- test locks::pressure::trick_room_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Haze from 42 PP | 40 PP | 41 PP | [18e2f134][game-18e2f134] <!-- test locks::pressure::haze_costs_two_pp_against_pressure --> <!-- observed 41, expected 40 --> |
| Perish Song from 7 PP | 5 PP | 6 PP | [18e2f134][game-18e2f134] <!-- test locks::pressure::perish_song_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The same seven moves against Insomnia | Each costs 1 PP. |
| Spikes, Toxic Spikes, and Growl against Pressure | Each costs 2 PP. |
| Aqua Tail misses or hits Protect against Pressure. | Aqua Tail costs 2 PP. |
| Swords Dance, Reflect, and Recover against Pressure | Each costs 1 PP. |
| Tackle starts with 1 PP against Pressure. | Tackle hits. The PP count stops at 0. |

The scripts for [Haze and Trick Room](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L1060-L1086) omit the `hastarget` command.
The same omission occurs in [three field moves](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L1601-L1620) and [two weather moves](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L1891-L1904).
This command [checks Pressure](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1113-L1152).
All 58 tests in this group passed when a separate build included the command for those moves.

## Choice lock before the first move

**Rule to confirm.** The [item text](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/items/descriptions.asm#L1178-L1191) and [ability text](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/abilities/descriptions.asm#L895-L897) do not specify when the lock starts.
These [tests](../tests/battles/locks/choice.rs) use the order in Pokémon Showdown.
Its [action routine](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L295-L329) checks interruptions before the [move event](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L476).
The [Choice items](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L969-L1031) and [Gorilla Tactics](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L1644-L1662) use that event for the lock.

Primeape selects Tackle for the first time.
The interruption prevents the attack.
Primeape keeps all PP for both moves.
The table gives the available moves on the next turn.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Choice Band, player, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::player_band_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Band, opponent, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::opponent_band_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Band, player, full paralysis | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::band_permits_another_move_after_full_paralysis --> <!-- observed 1, expected 2 --> |
| Choice Band, opponent, freeze | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::band_permits_another_move_after_freeze_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Band, player, flinch | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::player_band_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |
| Choice Band, opponent, flinch | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::opponent_band_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |
| Choice Specs, player, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::player_specs_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Specs, opponent, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::opponent_specs_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Scarf, player, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::player_scarf_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Scarf, opponent, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::opponent_scarf_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, player, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::player_gorilla_tactics_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, opponent, sleep | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::opponent_gorilla_tactics_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, player, full paralysis | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::gorilla_tactics_permits_another_move_after_full_paralysis --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, opponent, freeze | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::gorilla_tactics_permits_another_move_after_freeze_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, player, flinch | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::player_gorilla_tactics_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, opponent, flinch | Water Gun or Tackle | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::choice::opponent_gorilla_tactics_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Primeape wakes up or thaws before the attack. | Tackle uses 1 PP. Only Tackle is available. |
| The paralysis or flinch check permits the attack. | Only Tackle is available. |
| Aqua Tail hits, misses, or hits Protect. | Only Aqua Tail is available. |

The game records the [player selection](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L5190-L5202) and [opponent selection](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L5864-L5875) before the attack.
A separate build set the lock after PP use.
All 102 tests for Choice, Encore, Disable, and the interaction of restrictions passed in that build.

## Struggle recoil

[The tests](../tests/battles/locks/struggle.rs) set all PP to zero.
The [reference calculation](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L1369-L1379) rounds one quarter of maximum HP to the nearest integer.
It rounds a half point up.
The [game calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/battle.asm#L175-L190) discards the fraction.
Confirm the intended rule for the [Struggle routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5938-L5940).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player with 130 maximum HP | Lose 33 HP. | Lose 32 HP. | [18e2f134][game-18e2f134] <!-- test locks::struggle::player_recoil_rounds_up_at_half_hp --> <!-- observed 32, expected 33 --> |
| Player with 131 maximum HP | Lose 33 HP. | Lose 32 HP. | [18e2f134][game-18e2f134] <!-- test locks::struggle::player_recoil_rounds_up_at_three_quarters --> <!-- observed 32, expected 33 --> |
| Opponent with 130 maximum HP | Lose 33 HP. | Lose 32 HP. | [18e2f134][game-18e2f134] <!-- test locks::struggle::opponent_recoil_rounds_up_at_half_hp --> <!-- observed 32, expected 33 --> |
| Opponent with 131 maximum HP | Lose 33 HP. | Lose 32 HP. | [18e2f134][game-18e2f134] <!-- test locks::struggle::opponent_recoil_rounds_up_at_three_quarters --> <!-- observed 32, expected 33 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| 132 or 133 maximum HP on either side | Struggle removes 33 HP. |
| Rock Head or Magic Guard | The ability prevents Double-Edge recoil. It permits Struggle recoil. |
| The target uses Protect. | Struggle causes no damage or recoil. |

A separate build changed the calculation only for Struggle.
All 34 tests in this group passed on that build.

## Choice items from Trick

**Rule to confirm.** In the [reference for Trick](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L19851-L19878), each member receives its new item during the move.
The [Choice items](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L969-L1031) start a lock when the holder uses a move with the item.
From generation V, [Trick cannot cause a lock](https://wiki.pokemonwiki.com/wiki/こだわり系アイテム) if the user receives the Choice item during Trick.
The [tests](../tests/battles/locks/exchange.rs) check that each member has the correct item.
The table gives the moves available on the next turn.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player receives Choice Band after Tackle. | Tackle or Water Gun | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::exchange::player_band_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Player uses Trick to get Choice Band. | Trick or Water Gun | Trick only | [18e2f134][game-18e2f134] <!-- test locks::exchange::player_trick_does_not_lock_itself_when_it_takes_the_band --> <!-- observed 1, expected 2 --> |
| Player receives Choice Scarf after Tackle. | Tackle or Water Gun | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::exchange::player_scarf_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Player uses Trick to get Choice Scarf. | Trick or Water Gun | Trick only | [18e2f134][game-18e2f134] <!-- test locks::exchange::player_trick_does_not_lock_itself_when_it_takes_the_scarf --> <!-- observed 1, expected 2 --> |
| Player receives Choice Specs after Tackle. | Tackle or Water Gun | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::exchange::player_specs_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Player uses Trick to get Choice Specs. | Trick or Water Gun | Trick only | [18e2f134][game-18e2f134] <!-- test locks::exchange::player_trick_does_not_lock_itself_when_it_takes_the_specs --> <!-- observed 1, expected 2 --> |
| Opponent receives Choice Band after Tackle. | Tackle or Water Gun | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::exchange::opponent_band_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Opponent uses Trick to get Choice Band. | Trick or Water Gun | Trick only | [18e2f134][game-18e2f134] <!-- test locks::exchange::opponent_trick_does_not_lock_itself_when_it_takes_the_band --> <!-- observed 1, expected 2 --> |
| Opponent receives Choice Scarf after Tackle. | Tackle or Water Gun | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::exchange::opponent_scarf_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Opponent uses Trick to get Choice Scarf. | Trick or Water Gun | Trick only | [18e2f134][game-18e2f134] <!-- test locks::exchange::opponent_trick_does_not_lock_itself_when_it_takes_the_scarf --> <!-- observed 1, expected 2 --> |
| Opponent receives Choice Specs after Tackle. | Tackle or Water Gun | Tackle only | [18e2f134][game-18e2f134] <!-- test locks::exchange::opponent_specs_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Opponent uses Trick to get Choice Specs. | Trick or Water Gun | Trick only | [18e2f134][game-18e2f134] <!-- test locks::exchange::opponent_trick_does_not_lock_itself_when_it_takes_the_specs --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew gives the item to Eevee before Tackle. | Eevee can use only Tackle. |
| Trick gives Leftovers to the user. | Trick and Water Gun are available. |
| Knock Off or Trick removes the Choice Band. | The former holder can select a different move. |

The [item exchange](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/trick.asm#L28-L59) keeps the move selection from before the exchange.
A separate build checked the held item when the move used PP.
All 26 exchange tests passed in that build.

## Rage before the next action

The [tests](../tests/battles/locks/rage.rs) use Rage on the first turn.
Mew selects Splash on the next turn.
Quick Attack hits Mew before Splash.
The [later rule](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L14538-L14554) keeps Rage active until Mew uses a different move.
The [earlier rule](https://pokemondb.net/move/rage) uses the selection instead.
Confirm the intended rule for this game.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player selects Splash after Rage. | Attack increases by one stage. | Attack stays at 0 stages. | [18e2f134][game-18e2f134] <!-- test locks::rage::player_quick_attack_reaches_rage_before_splash --> <!-- observed 0, expected 1 --> |
| Opponent selects Splash after Rage. | Attack increases by one stage. | Attack stays at 0 stages. | [18e2f134][game-18e2f134] <!-- test locks::rage::opponent_quick_attack_reaches_rage_before_splash --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Quick Attack hits before the first use of Rage. | Attack stays at 0 stages. |
| Quick Attack hits before the second use of Rage. | Attack increases by one stage. |
| Tackle hits after Splash. | Attack stays at 0 stages. |
| Double Kick hits twice after Rage. | Attack increases by two stages. The game shows two messages. |

The game clears Rage during [player selection](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L532-L538) and [opponent selection](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L5884-L5891).
A separate build cleared Rage at the start of the next move.
All 22 Rage tests in this group passed in that build.

## Bad poison after Baton Pass

The [tests](../tests/battles/switches/status.rs) start with bad poison on Mew and Magikarp.
Mew uses Splash on turn 1 and Baton Pass on turn 2.
Magikarp must start with a new [poison count](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L136-L160).
The [switch rule](https://bulbapedia.bulbagarden.net/wiki/Poison_(status_condition)#Generation_III_and_IV) resets the count.
The first loss is 1/16 of maximum HP, rounded down.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses Baton Pass. Check the count. | The count is 1. | The count is 2. | [18e2f134][game-18e2f134] <!-- test switches::status::player_baton_pass_starts_a_new_toxic_count --> <!-- observed 2, expected 1 --> |
| Player uses Baton Pass. Check the HP loss. | Magikarp loses 5 HP. | Magikarp loses 10 HP. | [18e2f134][game-18e2f134] <!-- test switches::status::player_baton_pass_starts_at_one_sixteenth_after_poison --> <!-- observed 10, expected 5 --> |
| Opponent uses Baton Pass. Check the count. | The count is 1. | The count is 2. | [18e2f134][game-18e2f134] <!-- test switches::status::opponent_baton_pass_starts_a_new_toxic_count --> <!-- observed 2, expected 1 --> |
| Opponent uses Baton Pass. Check the HP loss. | Magikarp loses 5 HP. | Magikarp loses 10 HP. | [18e2f134][game-18e2f134] <!-- test switches::status::opponent_baton_pass_starts_at_one_sixteenth_after_poison --> <!-- observed 10, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew has bad poison. Use a normal switch. | The count is 1. Magikarp loses 5 HP. |
| Mew is healthy. Use Baton Pass. | The count is 1. Magikarp loses 5 HP. |
| Magikarp is healthy. Mew has bad poison. Use Baton Pass. | Magikarp stays healthy and loses no HP. |

[Baton Pass](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L1204-L1235) skips the reset of the [player count](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3270-L3278) and the [opponent count](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3088-L3097).
The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L608-L642) then increases the previous count.
A separate build reset this count on entry.
All 50 status and transfer tests passed in that build.

## A trap after the opponent leaves

In the [tests](../tests/battles/switches/traps.rs), the opponent traps Eevee on turn 1.
The opponent then uses Baton Pass.
The [binding effect](https://bulbapedia.bulbagarden.net/wiki/Bound#Generation_II) must end when its source leaves.
The HP check measures only the loss at the end of turn 2.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Wrap. Check the next switch. | The player can switch. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_wrap_ends_when_the_source_uses_baton_pass --> <!-- observed false, expected true --> |
| Wrap. Check the HP loss. | Eevee loses no HP. | Eevee loses 16 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_wrap_damage_ends_when_the_source_uses_baton_pass --> <!-- observed 16, expected 0 --> |
| Fire Spin. Check the next switch. | The player can switch. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_fire_spin_ends_when_the_source_uses_baton_pass --> <!-- observed false, expected true --> |
| Fire Spin. Check the HP loss. | Eevee loses no HP. | Eevee loses 16 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_fire_spin_damage_ends_when_the_source_uses_baton_pass --> <!-- observed 16, expected 0 --> |
| Whirlpool. Check the next switch. | The player can switch. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_whirlpool_ends_when_the_source_uses_baton_pass --> <!-- observed false, expected true --> |
| Whirlpool. Check the HP loss. | Eevee loses no HP. | Eevee loses 16 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_whirlpool_damage_ends_when_the_source_uses_baton_pass --> <!-- observed 16, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player sets the trap and uses Baton Pass. | The opponent can switch and loses no HP at the end of the turn. |
| The opponent sets the trap and uses a normal switch. | The player can switch. |
| The opponent sets the trap and uses U-turn. | The player loses no HP at the end of the turn. |
| The opponent sets the trap and stays in battle. | The game refuses the switch. |

The [player routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3211-L3216) clears the trap on the opponent.
The [opponent routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L1405-L1430) does not clear the trap on the player.
A separate build also cleared the trap on the player when the opponent sent out a replacement.
All 96 original trap tests passed in that build.
The [revised tests](#binding-after-the-target-uses-baton-pass) also require the game to clear binding when the target leaves.

## Move history after Baton Pass

In the [tests](../tests/battles/switches/history.rs), the opponent uses Baton Pass before the player acts.
The replacement has not used a move.
[Disable](https://bulbapedia.bulbagarden.net/wiki/Disable_(move)#Effect) and [Encore](https://bulbapedia.bulbagarden.net/wiki/Encore_(move)#Effect) must fail.
[Sketch](https://bulbapedia.bulbagarden.net/wiki/Sketch_(move)#Effect) must stay in the move list.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Disable against Mew. Baton Pass is in slot 2. | No move has a restriction. | The game applies Disable to Baton Pass. | [18e2f134][game-18e2f134] <!-- test switches::history::opponent_disable_cannot_select_the_previous_members_baton_pass --> <!-- observed Some(BATON_PASS), expected None --> |
| Disable against Eevee. Baton Pass is in slot 1. | No move has a restriction. | The game applies Disable to Baton Pass. | [18e2f134][game-18e2f134] <!-- test switches::history::opponent_a_different_slot_cannot_inherit_disable --> <!-- observed Some(BATON_PASS), expected None --> |
| Encore against Mew. Baton Pass is in slot 2. | No move has a restriction. | The game applies Encore to Baton Pass. | [18e2f134][game-18e2f134] <!-- test switches::history::opponent_encore_cannot_select_the_previous_members_baton_pass --> <!-- observed Some(BATON_PASS), expected None --> |
| Encore against Eevee. Baton Pass is in slot 1. | No move has a restriction. | The game applies Encore to Baton Pass. | [18e2f134][game-18e2f134] <!-- test switches::history::opponent_a_different_slot_cannot_inherit_encore --> <!-- observed Some(BATON_PASS), expected None --> |
| Sketch against Eevee. Eevee knows only Tackle. | Smeargle keeps Sketch. | Smeargle learns Baton Pass. | [18e2f134][game-18e2f134] <!-- test switches::history::opponent_sketch_cannot_copy_a_departing_members_baton_pass --> <!-- observed BATON_PASS, expected SKETCH --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player uses Baton Pass first. | Disable and Encore have no effect. Smeargle keeps Sketch. |
| The opponent uses U-turn or Volt Switch first. | Disable and Encore have no effect. Smeargle keeps Sketch. |
| The opponent uses Splash and stays in battle. | Sketch copies Splash. |
| Eevee does not know Baton Pass. | Disable and Encore have no effect. |

The [player routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3204-L3211) clears both last moves.
The [normal opponent reset](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L3077-L3083) also clears them.
Baton Pass skips that reset.
[Disable and Encore](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/encore_disable.asm#L19-L37) and [Sketch](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/sketch.asm#L21-L33) read the old value.
A separate build cleared the last opponent move on entry.
All 52 move history tests passed in that build.

## Switch items and a substitute

The [tests](../tests/battles/switches/activation.rs) start with a substitute that has 43 HP.
The attack damages only the substitute.
The holder must keep the [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) or [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect).
The Red Card can force the attacker to switch.
The Eject Button can cause the holder to switch.
The first column identifies the attacker.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses Tackle. Check the Eject Button. | The holder keeps the Eject Button. | The holder loses the Eject Button. | [18e2f134][game-18e2f134] <!-- test switches::activation::player_eject_button_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected EJECT_BUTTON --> |
| Player uses Seismic Toss for 42 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [18e2f134][game-18e2f134] <!-- test switches::activation::player_eject_button_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Player uses Seismic Toss for 43 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [18e2f134][game-18e2f134] <!-- test switches::activation::player_eject_button_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |
| Player uses Tackle. Check the Red Card. | The holder keeps the Red Card. | The holder loses the Red Card. | [18e2f134][game-18e2f134] <!-- test switches::activation::player_red_card_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected RED_CARD --> |
| Player uses Seismic Toss for 42 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [18e2f134][game-18e2f134] <!-- test switches::activation::player_red_card_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Player uses Seismic Toss for 43 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [18e2f134][game-18e2f134] <!-- test switches::activation::player_red_card_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |
| Opponent uses Tackle. Check the Eject Button. | The holder keeps the Eject Button. | The holder loses the Eject Button. | [18e2f134][game-18e2f134] <!-- test switches::activation::opponent_eject_button_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected EJECT_BUTTON --> |
| Opponent uses Seismic Toss for 42 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [18e2f134][game-18e2f134] <!-- test switches::activation::opponent_eject_button_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Opponent uses Seismic Toss for 43 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [18e2f134][game-18e2f134] <!-- test switches::activation::opponent_eject_button_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |
| Opponent uses Tackle. Check the Red Card. | The holder keeps the Red Card. | The holder loses the Red Card. | [18e2f134][game-18e2f134] <!-- test switches::activation::opponent_red_card_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected RED_CARD --> |
| Opponent uses Seismic Toss for 42 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [18e2f134][game-18e2f134] <!-- test switches::activation::opponent_red_card_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Opponent uses Seismic Toss for 43 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [18e2f134][game-18e2f134] <!-- test switches::activation::opponent_red_card_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Tackle hits the holder directly. | The item activates. |
| Crobat has Infiltrator. Seismic Toss hits the holder directly. | The item activates. The substitute takes no damage. |
| The holder faints from the hit. | The holder keeps the item. |
| There is no live replacement. | The holder keeps the item. |

The [item check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3750-L3761) does not test which target took the damage.
A separate build skipped this check for hits on a substitute.
All 56 activation tests passed in that build.

## Eject Button after a switch move

In the [tests](../tests/battles/switches/precedence.rs), Octillery hits Snorlax with a switch move.
Snorlax survives.
Both teams have one reserve.
The [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect) must activate and replace Snorlax.
The tests use the [Generation VII item rules](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/CHANGELOG.md#L752) for Octillery.
Confirm the intended rule for the attacker.

Generation IX permits both members to switch.
The holder must switch under either rule.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses U-turn. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_eject_button_is_consumed_after_u_turn --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Player uses U-turn. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_eject_button_replaces_the_target_after_u_turn --> <!-- observed 1, expected 2 --> |
| Player uses U-turn. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_eject_button_keeps_the_u_turn_user_in_battle --> <!-- observed 2, expected 1 --> |
| Player uses Volt Switch. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_eject_button_is_consumed_after_volt_switch --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Player uses Volt Switch. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_eject_button_replaces_the_target_after_volt_switch --> <!-- observed 1, expected 2 --> |
| Player uses Volt Switch. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_eject_button_keeps_the_volt_switch_user_in_battle --> <!-- observed 2, expected 1 --> |
| Opponent uses U-turn. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_eject_button_is_consumed_after_u_turn --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Opponent uses U-turn. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_eject_button_replaces_the_target_after_u_turn --> <!-- observed 1, expected 2 --> |
| Opponent uses U-turn. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_eject_button_keeps_the_u_turn_user_in_battle --> <!-- observed 2, expected 1 --> |
| Opponent uses Volt Switch. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_eject_button_is_consumed_after_volt_switch --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Opponent uses Volt Switch. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_eject_button_replaces_the_target_after_volt_switch --> <!-- observed 1, expected 2 --> |
| Opponent uses Volt Switch. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_eject_button_keeps_the_volt_switch_user_in_battle --> <!-- observed 2, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery uses Tackle. | Slot 2 replaces Snorlax. |
| U-turn or Volt Switch misses. | Both members stay in battle. Snorlax keeps the item. |
| Snorlax has no item. | Slot 2 replaces Octillery. Snorlax stays in battle. |

The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5615-L5629) keeps the first request.
A separate build gave the item priority.
All 60 tests for the order of switch effects passed in that build.

## Red Card after a switch move

The [tests](../tests/battles/switches/precedence.rs) give Octillery one reserve.
Octillery leaves the battle under both rules.
The [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) must force that switch.
The tests check the item and the message separately.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses U-turn. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_red_card_is_consumed_after_u_turn --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Player uses U-turn. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_red_card_announces_the_forced_switch_after_u_turn --> <!-- observed false, expected true --> |
| Player uses Volt Switch. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_red_card_is_consumed_after_volt_switch --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Player uses Volt Switch. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_red_card_announces_the_forced_switch_after_volt_switch --> <!-- observed false, expected true --> |
| Opponent uses U-turn. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_red_card_is_consumed_after_u_turn --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Opponent uses U-turn. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_red_card_announces_the_forced_switch_after_u_turn --> <!-- observed false, expected true --> |
| Opponent uses Volt Switch. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_red_card_is_consumed_after_volt_switch --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Opponent uses Volt Switch. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_red_card_announces_the_forced_switch_after_volt_switch --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery uses Tackle. | The game announces the forced switch. |
| U-turn or Volt Switch misses. | Snorlax keeps the Red Card. |
| Snorlax has no item. | Octillery switches without a forced switch message. |

The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5615-L5629) keeps the move request.
The separate build gave the Red Card priority.
The game used the card and showed the message.

## Suction Cups and the Eject Button

In the [tests](../tests/battles/switches/precedence.rs), Octillery uses Tackle.
Snorlax has an [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect).
The game uses the item in both failed checks.
[Suction Cups](https://bulbapedia.bulbagarden.net/wiki/Suction_Cups_(Ability)#Effect) protects Octillery from a forced switch.
It must not prevent Snorlax from leaving.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player attacks with Suction Cups. | Slot 2 replaces Snorlax. | Snorlax stays in slot 1. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_the_attackers_suction_cups_cannot_block_eject_button --> <!-- observed 1, expected 2 --> |
| Opponent attacks with Suction Cups. | Slot 2 replaces Snorlax. | Snorlax stays in slot 1. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_the_attackers_suction_cups_cannot_block_eject_button --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery has Sniper. | Slot 2 replaces Snorlax. |
| Octillery has Suction Cups. Snorlax has a Red Card. | Snorlax uses the card. Octillery stays in battle. |

The [ability check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L868-L891) applies to both switch items.
The separate build omitted this check when the target switched.
Snorlax then left the battle.

## Red Card before recoil and recovery

Octillery starts with 75 HP in the [tests](../tests/battles/switches/precedence.rs).
Octillery uses Tackle on Snorlax.
The [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) must remove Octillery before its item changes its HP.
The tests read the HP of Octillery on the bench.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player holds a Life Orb. | Octillery keeps 75 HP. | Octillery has 60 HP. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_red_card_prevents_life_orb_damage --> <!-- observed 60, expected 75 --> |
| Player holds a Shell Bell. | Octillery keeps 75 HP. | Octillery has 78 HP. | [18e2f134][game-18e2f134] <!-- test switches::precedence::player_red_card_prevents_shell_bell_recovery --> <!-- observed 78, expected 75 --> |
| Opponent holds a Life Orb. | Octillery keeps 75 HP. | Octillery has 60 HP. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_red_card_prevents_life_orb_damage --> <!-- observed 60, expected 75 --> |
| Opponent holds a Shell Bell. | Octillery keeps 75 HP. | Octillery has 78 HP. | [18e2f134][game-18e2f134] <!-- test switches::precedence::opponent_red_card_prevents_shell_bell_recovery --> <!-- observed 78, expected 75 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use a Life Orb without a Red Card. | Octillery has 60 HP. |
| Use a Shell Bell without a Red Card. | Octillery has 78 HP. |

The [game checks the attacker first](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3701-L3704).
A separate build checked the Red Card first and omitted the attacker item for this switch.
Octillery kept 75 HP in all four cases.

## Eject Pack after an Attack boost

In the [tests](../tests/battles/switches/pack.rs), Mew holds an Eject Pack.
Snorlax uses Growl after Mew increases its Attack.
The [Eject Pack](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L1712-L1727) must respond to the decrease.
The tests check the active party slot.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses Growth. Attack falls from +1 to 0. | Slot 2 replaces Mew. | Mew stays in slot 1. | [18e2f134][game-18e2f134] <!-- test switches::pack::player_eject_pack_activates_from_plus_one_to_zero --> <!-- observed 1, expected 2 --> |
| Player uses Swords Dance. Attack falls from +2 to +1. | Slot 2 replaces Mew. | Mew stays in slot 1. | [18e2f134][game-18e2f134] <!-- test switches::pack::player_eject_pack_activates_from_plus_two_to_plus_one --> <!-- observed 1, expected 2 --> |
| Opponent uses Growth. Attack falls from +1 to 0. | Slot 2 replaces Mew. | Mew stays in slot 1. | [18e2f134][game-18e2f134] <!-- test switches::pack::opponent_eject_pack_activates_from_plus_one_to_zero --> <!-- observed 1, expected 2 --> |
| Opponent uses Swords Dance. Attack falls from +2 to +1. | Slot 2 replaces Mew. | Mew stays in slot 1. | [18e2f134][game-18e2f134] <!-- test switches::pack::opponent_eject_pack_activates_from_plus_two_to_plus_one --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Growl reduces Attack from 0 to −1. | Slot 2 replaces Mew. The pack is gone. |
| Contrary reverses the decrease. | The holder stays in battle and keeps the pack. |
| Use White Herb with Growth or Swords Dance. | Mew keeps the herb. The final stage is 0 or +1. |
| Use White Herb without an Attack boost. | The herb restores Attack to 0. Mew stays in battle. |

The [item routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3548-L3580) tests for a stage below 0.
A separate build recorded a successful decrease and used that result for the Eject Pack.
All 48 tests for the pack and the first replacement passed in that build.

## Infiltrator against Mist

The [tests](../tests/battles/screens/mist.rs) use the player item `GUARD_SPEC`.
The game shows “Guard Stats” for this item.
It gives Mew the effect of [Mist](https://bulbapedia.bulbagarden.net/wiki/Guard_Spec.#Effect).
Crobat then uses the move with [Infiltrator](https://bulbapedia.bulbagarden.net/wiki/Infiltrator_(Ability)#Effect).
All stat stages start at 0.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Growl. | Attack falls to −1. | Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_growl --> <!-- observed 0, expected -1 --> |
| Leer. | Defense falls to −1. | Defense stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_leer --> <!-- observed 0, expected -1 --> |
| Screech. | Defense falls to −2. | Defense stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_screech --> <!-- observed 0, expected -2 --> |
| Charm. | Attack falls to −2. | Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_charm --> <!-- observed 0, expected -2 --> |
| String Shot. | Speed falls to −2. | Speed stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_string_shot --> <!-- observed 0, expected -2 --> |
| Flash. | Accuracy falls to −1. | Accuracy stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_flash --> <!-- observed 0, expected -1 --> |
| Mud-Slap. | Accuracy falls to −1. | Accuracy stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_mud_slap --> <!-- observed 0, expected -1 --> |
| Bulldoze. | Speed falls to −1. | Speed stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_bulldoze --> <!-- observed 0, expected -1 --> |
| Shadow Ball. | Special Defense falls to −1. | Special Defense stays at 0. | [18e2f134][game-18e2f134] <!-- test screens::mist::infiltrator_bypasses_mist_with_shadow_ball --> <!-- observed 0, expected -1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Crobat has Inner Focus. Mew has Mist. | Each move leaves the stat at 0. |
| Crobat has Inner Focus. Mew has no Mist. | All nine moves lower the specified stat. |
| Mew uses Close Combat with Mist. | Defense falls to −1. |
| Use Safeguard and Guard Spec. in separate turns. | Each counter decreases separately. |

The [stat routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/stats.asm#L81-L96) checks Mist without a check for Infiltrator.
A separate build omitted the Mist check for Infiltrator.
All 31 Mist tests passed in that build.

## Solar Beam in adverse weather

The [tests](../tests/battles/weather/solar_beam.rs) use Raichu and Mew at level 50.
Raichu has 120 Special Attack.
Mew has 120 Special Defense.
The damage roll is 100 percent.
The critical hit roll is 23.

The [standard rule](https://bulbapedia.bulbagarden.net/wiki/Solar_Beam_(move)#Effect) gives a penalty in rain, a sandstorm, or hail.
The [reference calculation](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L17221-L17226) changes the power from 120 to 60.
The expected damage is `floor(22 × 60 ÷ 50) + 2 = 28` HP.
The tests use the HP change at impact to exclude damage from the weather.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player in rain, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::player_solar_beam_in_rain --> <!-- observed 54, expected 28 --> |
| Player in rain, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_rain --> <!-- observed 54, expected 28 --> |
| Player in a sandstorm, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::player_solar_beam_in_sand --> <!-- observed 54, expected 28 --> |
| Player in a sandstorm, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_sand --> <!-- observed 54, expected 28 --> |
| Player in hail, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::player_solar_beam_in_hail --> <!-- observed 54, expected 28 --> |
| Player in hail, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_hail --> <!-- observed 54, expected 28 --> |
| Opponent in rain, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::opponent_solar_beam_in_rain --> <!-- observed 54, expected 28 --> |
| Opponent in rain, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_rain --> <!-- observed 54, expected 28 --> |
| Opponent in a sandstorm, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::opponent_solar_beam_in_sand --> <!-- observed 54, expected 28 --> |
| Opponent in a sandstorm, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_sand --> <!-- observed 54, expected 28 --> |
| Opponent in hail, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::opponent_solar_beam_in_hail --> <!-- observed 54, expected 28 --> |
| Opponent in hail, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [18e2f134][game-18e2f134] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_hail --> <!-- observed 54, expected 28 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clear weather without an item. | Raichu charges for one turn. Mew loses 54 HP on the next turn. |
| Clear weather with a Power Herb. | Raichu uses the item. Mew loses 54 HP on the first turn of the move. |
| Sun with or without a Power Herb. | Raichu attacks immediately. Mew loses 54 HP. Raichu keeps the item if present. |
| Rain, sand, or hail. | Raichu charges without the item. A Power Herb permits an immediate attack and disappears. |

The [charge check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L573-L601) changes the turn of the attack.
The [power calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3899-L3917) uses the full power.
A separate build used half the base power in these three conditions.
All 20 Solar Beam tests and all 34 weather damage controls passed in that build.

## Freeze in sunlight

The [tests](../tests/battles/weather/freeze.rs) use Sunny Day and a roll of 0 for the freeze effect.
The target moves first.
It cannot thaw before the test reads its status.
[Sunlight](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)#Effect) must prevent a new freeze.
Cloud Nine is absent from all failed checks.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player target. Golduck takes a hit from Ice Beam. | Golduck stays healthy. | Golduck freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::player_sun_prevents_freeze_from_ice_beam --> <!-- observed Freeze, expected Healthy --> |
| Player target. Golduck takes a hit from Ice Punch. | Golduck stays healthy. | Golduck freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::player_sun_prevents_freeze_from_ice_punch --> <!-- observed Freeze, expected Healthy --> |
| Player target. Golduck takes a hit from Blizzard. | Golduck stays healthy. | Golduck freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::player_sun_prevents_freeze_from_blizzard --> <!-- observed Freeze, expected Healthy --> |
| Player target. Ice Beam hits Dewgong, an Ice type. | Dewgong stays healthy. | Dewgong freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::player_ice_type_resists_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Player target. Ice Beam hits Mew with Safeguard. | Mew stays healthy. | Mew freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::player_safeguard_prevents_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Player target. Ice Beam hits Eevee with a burn. | Eevee keeps the burn. | Eevee freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::player_ice_beam_keeps_the_burn_in_sun --> <!-- observed Freeze, expected Burn --> |
| Player target. Ice Beam hits Eevee with poison. | Eevee keeps the poison. | Eevee freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::player_ice_beam_keeps_poison_in_sun --> <!-- observed Freeze, expected Poison --> |
| Opponent target. Golduck takes a hit from Ice Beam. | Golduck stays healthy. | Golduck freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::opponent_sun_prevents_freeze_from_ice_beam --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Golduck takes a hit from Ice Punch. | Golduck stays healthy. | Golduck freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::opponent_sun_prevents_freeze_from_ice_punch --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Golduck takes a hit from Blizzard. | Golduck stays healthy. | Golduck freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::opponent_sun_prevents_freeze_from_blizzard --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Ice Beam hits Dewgong, an Ice type. | Dewgong stays healthy. | Dewgong freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::opponent_ice_type_resists_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Ice Beam hits Mew with Safeguard. | Mew stays healthy. | Mew freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::opponent_safeguard_prevents_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Ice Beam hits Eevee with a burn. | Eevee keeps the burn. | Eevee freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::opponent_ice_beam_keeps_the_burn_in_sun --> <!-- observed Freeze, expected Burn --> |
| Opponent target. Ice Beam hits Eevee with poison. | Eevee keeps the poison. | Eevee freezes. | [18e2f134][game-18e2f134] <!-- test weather::freeze::opponent_ice_beam_keeps_poison_in_sun --> <!-- observed Freeze, expected Poison --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clear weather. Golduck has Damp. | All three attacks can freeze Golduck on a roll of 0. |
| Sunlight. Golduck has Cloud Nine. | All three attacks can freeze Golduck on a roll of 0. |
| Sunlight. Golduck has Damp. | All three attacks leave Golduck healthy on a roll of 10. |
| Clear weather. Ice Beam hits Dewgong or Mew with Safeguard. | Both targets stay healthy. |
| Clear weather. Ice Beam hits Eevee with a burn or poison. | Eevee keeps its status. |
| Eevee is frozen before Sunny Day. | A roll of 0 thaws Eevee. A roll of 1 leaves Eevee frozen. |

The [sunlight check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4934-L4944) returns with the zero flag set.
The [caller](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5209-L5215) accepts that result as permission to freeze the target.
The game omits the usual type and status checks.
A separate build cleared the zero flag on this return.
All 44 tests in this group passed in that build.

## Survival after confusion damage

The [tests](../tests/battles/status/survival.rs) give Geodude +6 Attack and −6 Defense.
Magikarp uses Confuse Ray.
Geodude hits itself on the next turn.
The damage exceeds 115 HP, the maximum for this Geodude.

[Sturdy](https://bulbapedia.bulbagarden.net/wiki/Sturdy_(Ability)#Effect) and [Focus Sash](https://bulbapedia.bulbagarden.net/wiki/Focus_Sash#Effect) can prevent a knockout from confusion at full HP.
[Focus Band](https://bulbapedia.bulbagarden.net/wiki/Focus_Band#Effect) can also protect an injured holder.
The test records the [random number](tests.md) that the game requests.
[Focus Band](https://wiki.pokemonwiki.com/wiki/きあいのハチマキ) has a 10% chance to save the holder.
The range is 0 to 99. A missing roll is an error even if the final HP is correct.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Sturdy at full HP. | Geodude survives with 1 HP. | Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::player_sturdy_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Player. Focus Sash at full HP. | Geodude uses the item and survives with 1 HP. | Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::player_focus_sash_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Player. Focus Band at 20 HP. Roll 9. | The game uses 9. Geodude survives with 1 HP. | The game skips the check. Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::player_focus_band_stops_confusion_on_9 --> <!-- observed [], expected [(100, 9)] --> |
| Player. Focus Band at 20 HP. Roll 10. | The game uses 10. Geodude faints. | The game skips the check. Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::player_focus_band_checks_confusion_and_fails_on_10 --> <!-- observed [], expected [(100, 10)] --> |
| Opponent. Sturdy at full HP. | Geodude survives with 1 HP. | Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::opponent_sturdy_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Opponent. Focus Sash at full HP. | Geodude uses the item and survives with 1 HP. | Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::opponent_focus_sash_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Opponent. Focus Band at 20 HP. Roll 9. | The game uses 9. Geodude survives with 1 HP. | The game skips the check. Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::opponent_focus_band_stops_confusion_on_9 --> <!-- observed [], expected [(100, 9)] --> |
| Opponent. Focus Band at 20 HP. Roll 10. | The game uses 10. Geodude faints. | The game skips the check. Geodude faints. | [18e2f134][game-18e2f134] <!-- test status::survival::opponent_focus_band_checks_confusion_and_fails_on_10 --> <!-- observed [], expected [(100, 10)] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Full HP with Rock Head and no item. | Geodude faints. |
| 20 HP with Sturdy or Focus Sash. | Geodude faints. |
| Full HP with Focus Sash. Geodude uses Splash. | Geodude keeps 115 HP and the item. |
| 20 HP with Focus Band. Dragon Rage hits. | The game uses the specified roll. Geodude survives on 9 and faints on 10. |

The [confusion routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L733-L752) sends the damage to a [separate routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4690-L4705).
The [survival checks](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2678-L2705) apply to the direct hit.

## Recharge after a late hit

In these [tests](../tests/battles/status/late_flinch.rs), Mew moves first and hits Koffing.
Koffing uses Tackle with King’s Rock, Razor Fang, or Stench.
The test supplies 9 for the flinch check.
On the next turn, the test selects Swords Dance if the menu permits the move.

A [flinch](https://bulbapedia.bulbagarden.net/wiki/Flinch) cannot prevent an action that is complete.
The [recharge rule](https://bulbapedia.bulbagarden.net/wiki/Hyper_Beam_(move)#Generation_II) requires Mew to wait one turn after the hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Hyper Beam. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::player_hyper_beam_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Hyper Beam. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::player_hyper_beam_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Hyper Beam. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::player_hyper_beam_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Giga Impact. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::player_giga_impact_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Giga Impact. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::player_giga_impact_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Giga Impact. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::player_giga_impact_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Hyper Beam. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::opponent_hyper_beam_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Hyper Beam. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::opponent_hyper_beam_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Hyper Beam. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::opponent_hyper_beam_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Giga Impact. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::opponent_giga_impact_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Giga Impact. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::opponent_giga_impact_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Giga Impact. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [18e2f134][game-18e2f134] <!-- test status::late_flinch::opponent_giga_impact_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Tackle with King’s Rock or Razor Fang. Value 10. | Mew recharges after either move. |
| Tackle with Stench. Value 10. | Mew recharges after either move. |
| Headbutt. Values 29 and 30. | Mew recharges after either move. |

The [move check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5693-L5715) verifies which member moved first.
The [item and ability check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3412-L3438) skips this step.
Both paths can [clear the recharge flag](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L6068-L6073).
A comparison build checked the turn order on both paths.
All 32 tests passed in that build.

## Flinches with Covert Cloak

In the [flinch tests](../tests/battles/status/flinch.rs), Eevee holds [Covert Cloak](https://bulbapedia.bulbagarden.net/wiki/Covert_Cloak#Effect).
Koffing or Sylveon uses Tackle before Eevee can use Swords Dance.
[Serene Grace](https://bulbapedia.bulbagarden.net/wiki/Flinch#Generation_V_onwards) doubles the chance of a flinch from King’s Rock or Razor Fang.
The cloak must prevent the flinch in both cases.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. King’s Rock. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_kings_rock_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Player. Razor Fang. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_razor_fang_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Player. Stench. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_stench_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Player. Serene Grace with King’s Rock. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_serene_grace_with_kings_rock_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |
| Player. Serene Grace with Razor Fang. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_serene_grace_with_razor_fang_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |
| Opponent. King’s Rock. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_kings_rock_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Opponent. Razor Fang. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_razor_fang_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Opponent. Stench. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_stench_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Opponent. Serene Grace with King’s Rock. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_serene_grace_with_kings_rock_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |
| Opponent. Serene Grace with Razor Fang. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_serene_grace_with_razor_fang_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Headbutt against Covert Cloak. Value 29. | Eevee can use Swords Dance. |
| No cloak. King’s Rock, Razor Fang, or Stench. | Eevee flinches on 9 and acts on 10. |
| No cloak. Serene Grace with either item. | Eevee flinches on 19 and acts on 20. |
| Caterpie with Shield Dust. King’s Rock, Razor Fang, or Stench. | Caterpie can use Swords Dance. |

The [move check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2370-L2388) tests for Shield Dust and Covert Cloak.
The [extra flinch check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3412-L3438) tests only for Shield Dust.
A comparison build also checked the held item.
All 92 tests for flinches from direct hits passed in that build.

## Flinches after a substitute breaks

In these [tests](../tests/battles/status/flinch.rs), Eevee makes a substitute on turn one.
On turn two, Koffing uses Tackle first.
The hit removes the substitute.
Eevee keeps its HP.
A [substitute](https://bulbapedia.bulbagarden.net/wiki/Flinch#Effect) must also prevent a flinch from this hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. King’s Rock. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_kings_rock_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Player. Razor Fang. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_razor_fang_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Player. Stench. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test status::flinch::player_stench_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Opponent. King’s Rock. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_kings_rock_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Opponent. Razor Fang. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_razor_fang_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Opponent. Stench. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test status::flinch::opponent_stench_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The substitute absorbs Tackle and stays in place. | Eevee uses Swords Dance. |
| Headbutt breaks the substitute. | Eevee uses Swords Dance. |

The [hit routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3236-L3245) checks for a substitute after damage.
A comparison build also checked [what the attack hit](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1327-L1334) before the [extra flinch check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3412-L3438).
All 16 substitute tests passed in that build.

## Protection against Poison Touch

In the [Poison Touch tests](../tests/battles/status/poison_touch.rs), Grimer hits Caterpie with Tackle.
The test supplies 2 for the chance of poison.
[Shield Dust](https://bulbapedia.bulbagarden.net/wiki/Shield_Dust_(Ability)#Effect) and [Covert Cloak](https://bulbapedia.bulbagarden.net/wiki/Covert_Cloak#Effect) must each prevent the effect of [Poison Touch](https://bulbapedia.bulbagarden.net/wiki/Poison_Touch_(Ability)#Effect).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Shield Dust. | Caterpie stays healthy. | Tackle poisons Caterpie. | [18e2f134][game-18e2f134] <!-- test status::poison_touch::player_shield_dust_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |
| Player. Covert Cloak. | Caterpie stays healthy. | Tackle poisons Caterpie. | [18e2f134][game-18e2f134] <!-- test status::poison_touch::player_covert_cloak_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |
| Opponent. Shield Dust. | Caterpie stays healthy. | Tackle poisons Caterpie. | [18e2f134][game-18e2f134] <!-- test status::poison_touch::opponent_shield_dust_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |
| Opponent. Covert Cloak. | Caterpie stays healthy. | Tackle poisons Caterpie. | [18e2f134][game-18e2f134] <!-- test status::poison_touch::opponent_covert_cloak_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Run Away and no item. | Tackle poisons Caterpie on 2. Caterpie stays healthy on 3. |
| Water Gun with Poison Touch. | The target stays healthy. |
| Tackle with Sticky Hold. | The target stays healthy. |

[Poison Touch](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L842-L855) continues into the Poison Point routine.
This sets the flag that skips [both checks](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L861-L879).
A comparison build set the flag for an ability of the attacker.
All 14 Poison Touch tests passed in that build.

## Synchronize with a held orb

In the [orb tests](../tests/battles/status/synchronize.rs), Abra holds the orb.
Both members use Splash.
The orb gives Abra a status at the end of the turn.
A status from the user’s held item cannot activate [Synchronize](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Effect).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Flame Orb. | Machop stays healthy. | Synchronize burns Machop. | [18e2f134][game-18e2f134] <!-- test status::synchronize::player_synchronize_keeps_flame_orb_on_one_side --> <!-- observed Burn, expected Healthy --> |
| Player. Toxic Orb. | Machop stays healthy. | Synchronize badly poisons Machop. | [18e2f134][game-18e2f134] <!-- test status::synchronize::player_synchronize_keeps_toxic_orb_on_one_side --> <!-- observed Toxic, expected Healthy --> |
| Opponent. Flame Orb. | Machop stays healthy. | Synchronize burns Machop. | [18e2f134][game-18e2f134] <!-- test status::synchronize::opponent_synchronize_keeps_flame_orb_on_one_side --> <!-- observed Burn, expected Healthy --> |
| Opponent. Toxic Orb. | Machop stays healthy. | Synchronize badly poisons Machop. | [18e2f134][game-18e2f134] <!-- test status::synchronize::opponent_synchronize_keeps_toxic_orb_on_one_side --> <!-- observed Toxic, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Magic Guard and a Flame Orb. | Only Abra has a burn. |
| Abra has Magic Guard and a Toxic Orb. | Only Abra has bad poison. |
| Machop uses Ember on Abra with Synchronize. The attack burns Abra. | Synchronize burns Machop. |

The [orb routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L1026-L1057) uses the [attack routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5215-L5232).
A comparison build skipped Synchronize only for held orbs.
All four tests for a holder with Synchronize passed in that build.
The eight failures with a substitute remained.

## Synchronize through a substitute

In the [substitute tests](../tests/battles/status/synchronize.rs), Machop makes a substitute before it gives Abra a status.
Abra has [Synchronize](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Effect).
The ability must give Machop the same status.
The substitute must stay in place.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Will-O-Wisp. | Machop gets a burn. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::player_synchronize_returns_burn_through_a_substitute --> <!-- observed Healthy, expected Burn --> |
| Player. PoisonPowder. | Machop gets poison. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::player_synchronize_returns_poison_through_a_substitute --> <!-- observed Healthy, expected Poison --> |
| Player. Toxic. | Machop gets bad poison. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::player_synchronize_returns_bad_poison_through_a_substitute --> <!-- observed Healthy, expected Toxic --> |
| Player. Glare. | Machop gets paralysis. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::player_synchronize_returns_paralysis_through_a_substitute --> <!-- observed Healthy, expected Paralysis --> |
| Opponent. Will-O-Wisp. | Machop gets a burn. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::opponent_synchronize_returns_burn_through_a_substitute --> <!-- observed Healthy, expected Burn --> |
| Opponent. PoisonPowder. | Machop gets poison. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::opponent_synchronize_returns_poison_through_a_substitute --> <!-- observed Healthy, expected Poison --> |
| Opponent. Toxic. | Machop gets bad poison. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::opponent_synchronize_returns_bad_poison_through_a_substitute --> <!-- observed Healthy, expected Toxic --> |
| Opponent. Glare. | Machop gets paralysis. | Machop stays healthy. | [18e2f134][game-18e2f134] <!-- test status::synchronize::opponent_synchronize_returns_paralysis_through_a_substitute --> <!-- observed Healthy, expected Paralysis --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Magic Guard. Machop has a substitute. | Only Abra gets the status. |
| Abra has Synchronize and a Lum Berry. Machop has no substitute. | Machop gets the status. The berry cures Abra. |

[Synchronize](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L521-L550) uses the [move check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5415-L5425).
The [status check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4943-L4951) uses a flag to test for a substitute.
A comparison build bypassed the substitute for a status from an ability.
All eight checks passed in that build.
The four orb failures remained.

## Magic Guard against Liquid Ooze

In the [tests](../tests/battles/health/liquid_ooze.rs), Abra has Magic Guard and 60 HP.
Tentacool has Liquid Ooze and 12 HP.
Each move removes the last 12 HP from Tentacool.
[Liquid Ooze](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L2389-L2399) prevents recovery.
[Magic Guard](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L2452-L2461) prevents the indirect damage.

An [independent test](https://www.smogon.com/forums/threads/dp-research-thread-4-newer-still.35507/page-2) used a user with Magic Guard against Tentacool.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Absorb. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_absorb --> <!-- observed 54, expected 60 --> |
| Player. Mega Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_mega_drain --> <!-- observed 54, expected 60 --> |
| Player. Giga Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_giga_drain --> <!-- observed 54, expected 60 --> |
| Player. Drain Punch. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_drain_punch --> <!-- observed 54, expected 60 --> |
| Player. Leech Life. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_leech_life --> <!-- observed 54, expected 60 --> |
| Player. Draining Kiss. | Abra keeps 60 HP. | Abra has 51 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_draining_kiss --> <!-- observed 51, expected 60 --> |
| Player. Dream Eater. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_dream_eater --> <!-- observed 54, expected 60 --> |
| Opponent. Absorb. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_absorb --> <!-- observed 54, expected 60 --> |
| Opponent. Mega Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_mega_drain --> <!-- observed 54, expected 60 --> |
| Opponent. Giga Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_giga_drain --> <!-- observed 54, expected 60 --> |
| Opponent. Drain Punch. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_drain_punch --> <!-- observed 54, expected 60 --> |
| Opponent. Leech Life. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_leech_life --> <!-- observed 54, expected 60 --> |
| Opponent. Draining Kiss. | Abra keeps 60 HP. | Abra has 51 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_draining_kiss --> <!-- observed 51, expected 60 --> |
| Opponent. Dream Eater. | Abra keeps 60 HP. | Abra has 54 HP. | [18e2f134][game-18e2f134] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_dream_eater --> <!-- observed 54, expected 60 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Synchronize. Tentacool has Liquid Ooze. | Abra has 51 HP after Draining Kiss and 54 HP after the other moves. |
| Abra has Magic Guard. Tentacool has Clear Body. | Abra has 69 HP after Draining Kiss and 66 HP after the other moves. |

The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5124-L5144) checks Liquid Ooze before it subtracts HP.
A comparison build also checked Magic Guard before this subtraction.
All 42 tests passed in that build.

## Crash damage with Magic Guard

In the [tests](../tests/battles/health/crash.rs), Clefairy uses Hi Jump Kick at 145 HP.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) prevents crash damage.
[Rock Head](https://bulbapedia.bulbagarden.net/wiki/Rock_Head_(Ability)#Effect) permits crash damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. The accuracy check fails on 90. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [18e2f134][game-18e2f134] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_a_miss --> <!-- observed 72, expected 0 --> |
| Player. Mew uses Protect. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [18e2f134][game-18e2f134] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_protect --> <!-- observed 72, expected 0 --> |
| Player. Gastly is immune. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [18e2f134][game-18e2f134] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_a_ghost --> <!-- observed 72, expected 0 --> |
| Opponent. The accuracy check fails on 90. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [18e2f134][game-18e2f134] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_a_miss --> <!-- observed 72, expected 0 --> |
| Opponent. Mew uses Protect. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [18e2f134][game-18e2f134] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_protect --> <!-- observed 72, expected 0 --> |
| Opponent. Gastly is immune. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [18e2f134][game-18e2f134] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_a_ghost --> <!-- observed 72, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. Hi Jump Kick fails. | Clefairy loses 72 HP. |
| Clefairy has Magic Guard. Hi Jump Kick hits. | Clefairy keeps 145 HP. |
| Aerodactyl has Rock Head. Hi Jump Kick fails. | Aerodactyl loses half of its maximum HP. |

The [crash routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2796-L2811) subtracts HP after the miss message.
A comparison build checked Magic Guard first.
All 48 tests passed in that build.

## Reckless with Flare Blitz

In the [tests](../tests/battles/health/reckless.rs), Hitmonlee has 140 Attack.
Mew has 120 Defense.
The game uses the maximum regular damage value.
[Reckless](https://bulbapedia.bulbagarden.net/wiki/Reckless_(Ability)#Effect) increases the power of a recoil move by 20%.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Flare Blitz with Reckless. | Mew loses 75 HP. | Mew loses 63 HP. | [18e2f134][game-18e2f134] <!-- test health::reckless::player_reckless_boosts_flare_blitz --> <!-- observed 63, expected 75 --> |
| Opponent. Flare Blitz with Reckless. | Mew loses 75 HP. | Mew loses 63 HP. | [18e2f134][game-18e2f134] <!-- test health::reckless::opponent_reckless_boosts_flare_blitz --> <!-- observed 63, expected 75 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Flare Blitz with Limber. | Mew loses 63 HP. |
| Double-Edge or Brave Bird with Reckless. | Mew loses 75 HP. |
| Double-Edge or Brave Bird with Limber. | Mew loses 63 HP. |
| Tackle or Struggle with either ability. | Tackle removes 22 HP. Struggle removes 27 HP. |

The [ability routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L1892-L1907) checks two move effects.
Flare Blitz has a separate effect.
A comparison build included that effect in the check.
All 32 tests passed in that build.

## Belly Drum with Contrary

In the [tests](../tests/battles/health/belly_drum.rs), Shuckle has Contrary and 95 HP.
[Belly Drum](https://bulbapedia.bulbagarden.net/wiki/Belly_Drum_(move)#Effect) must fail at +6 Attack, even with Contrary.
At −6 Attack, [Contrary](https://bulbapedia.bulbagarden.net/wiki/Contrary_(Ability)#Effect) keeps Attack at −6.
Shuckle must still pay 47 HP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Attack at −6. | The move succeeds. Shuckle keeps 48 HP. | The move fails. Shuckle keeps 95 HP. | [18e2f134][game-18e2f134] <!-- test health::belly_drum::player_contrary_from_minus_6 --> <!-- observed 95, expected 48 --> |
| Player. Attack at +6. | The move fails. Shuckle keeps 95 HP. | The move succeeds. Shuckle keeps 48 HP. | [18e2f134][game-18e2f134] <!-- test health::belly_drum::player_contrary_from_plus_6 --> <!-- observed 48, expected 95 --> |
| Opponent. Attack at −6. | The move succeeds. Shuckle keeps 48 HP. | The move fails. Shuckle keeps 95 HP. | [18e2f134][game-18e2f134] <!-- test health::belly_drum::opponent_contrary_from_minus_6 --> <!-- observed 95, expected 48 --> |
| Opponent. Attack at +6. | The move fails. Shuckle keeps 95 HP. | The move succeeds. Shuckle keeps 48 HP. | [18e2f134][game-18e2f134] <!-- test health::belly_drum::opponent_contrary_from_plus_6 --> <!-- observed 48, expected 95 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Shuckle has Contrary. Attack starts at −5, −1, 0, +1, or +5. | Attack decreases to −6. Shuckle keeps 48 HP. |
| Shuckle has Gluttony. Attack starts at +6. | The move fails. Shuckle keeps 95 HP. |
| Shuckle has Gluttony. Attack starts at −6. | Attack increases to +6. Shuckle keeps 48 HP. |

The [move](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/belly_drum.asm#L1-L12) checks the result of the [reversed stat change](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/stats.asm#L49-L57).
A comparison build checked the initial Attack stage before the change.
All 50 tests passed in that build.

## Damp on the user of Explosion

The [tests](../tests/battles/health/explosion.rs) put [Damp](https://pokemondb.net/ability/damp) on the user, the target, or both.
Damp must prevent Explosion on either side of the field.
[Mew](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/pokemon/base_stats/mew.asm) can learn Skill Swap and Explosion.
Mew uses Skill Swap on [Golduck](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/pokemon/base_stats/golduck.asm) on turn 1 and Explosion on turn 2.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Golduck starts with Damp. | Golduck keeps 68 HP. The target keeps all HP. | Golduck faints. The target loses HP. | [18e2f134][game-18e2f134] <!-- test health::explosion::player_damp_blocks_the_holders_own_explosion --> <!-- observed 0, expected 68 --> |
| Player. Mew gets Damp from Skill Swap. | Mew keeps 76 HP. The target keeps all HP. | Mew faints. The target loses HP. | [18e2f134][game-18e2f134] <!-- test health::explosion::player_damp_from_skill_swap_blocks_explosion --> <!-- observed 0, expected 76 --> |
| Opponent. Golduck starts with Damp. | Golduck keeps 68 HP. The target keeps all HP. | Golduck faints. The target loses HP. | [18e2f134][game-18e2f134] <!-- test health::explosion::opponent_damp_blocks_the_holders_own_explosion --> <!-- observed 0, expected 68 --> |
| Opponent. Mew gets Damp from Skill Swap. | Mew keeps 76 HP. The target keeps all HP. | Mew faints. The target loses HP. | [18e2f134][game-18e2f134] <!-- test health::explosion::opponent_damp_from_skill_swap_blocks_explosion --> <!-- observed 0, expected 76 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Only the target has Damp. The user has Swift Swim. | Both Pokémon keep all HP. |
| Both Pokémon have Damp. | Both Pokémon keep all HP. |
| Mew gets Swift Swim from Skill Swap. | Mew faints. The target loses HP. |
| The user has Mold Breaker or Neutralizing Gas. The target has Damp. | The user faints. The target loses HP. |

The [ability check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L917-L925) and the [Explosion routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/explosion.asm#L1-L4) read the ability of the target.
A comparison build also checked the ability of the user before HP loss.
All 46 tests for Explosion passed in that build.

## Magic Guard against Aftermath

In the [tests](../tests/battles/health/aftermath.rs), Clefairy has 145 HP.
Tackle removes the last HP of Electrode.
[Aftermath](https://bulbapedia.bulbagarden.net/wiki/Aftermath_(Ability)#Effect) causes indirect damage.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) must prevent this damage.
The [game description](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/abilities/descriptions.asm#L585-L588) limits damage to attacks.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Clefairy has Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 36 HP. | [18e2f134][game-18e2f134] <!-- test health::aftermath::player_magic_guard_prevents_aftermath_damage --> <!-- observed 36, expected 0 --> |
| Opponent. Clefairy has Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 36 HP. | [18e2f134][game-18e2f134] <!-- test health::aftermath::opponent_magic_guard_prevents_aftermath_damage --> <!-- observed 36, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. | Clefairy loses 36 HP. |
| Golduck has Damp or holds Protective Pads. | Golduck loses 0 HP. |
| Golduck uses Water Gun. | Golduck loses 0 HP. |
| Electrode survives the contact move. | The attacker loses 0 HP. |

The [Aftermath routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L625-L641) checks Damp and contact.
A comparison build also checked Magic Guard before damage.
All 26 tests passed in that build.

## Ghost Curse against a substitute

The [tests](../tests/battles/health/curse.rs) use the [Generation V rule](https://bulbapedia.bulbagarden.net/wiki/Curse_(move)#Generation_V) for a Ghost type.
Mew uses Substitute before Gastly uses Curse.
Mew has 132 HP after Substitute. Gastly has 105 HP.
The [game features](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/FEATURES.md#L50-L58) specify the type of Curse.
They do not specify the effect on a substitute.
The reference game uses the earlier rule. Confirm the intended rule before a game change.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Gastly uses Curse. | Gastly has 53 HP. Mew has 89 HP. | Gastly keeps 105 HP. Mew keeps 132 HP. The move fails. | [18e2f134][game-18e2f134] <!-- test health::curse::player_a_substitute_does_not_block_a_ghost_curse --> <!-- observed (105, 132), expected (53, 89) --> |
| Opponent. Gastly uses Curse. | Gastly has 53 HP. Mew has 89 HP. | Gastly keeps 105 HP. Mew keeps 132 HP. The move fails. | [18e2f134][game-18e2f134] <!-- test health::curse::opponent_a_substitute_does_not_block_a_ghost_curse --> <!-- observed (105, 132), expected (53, 89) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew uses Protect or Splash. | Gastly has 53 HP. Mew has 132 HP. |
| Mew uses Dig or Fly. | Gastly keeps 105 HP. Mew keeps 175 HP. |
| Gastly uses Curse again on the same target. | Gastly pays no more HP. Mew loses another 43 HP. |

A comparison build removed the [substitute check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/curse.asm#L14-L21) for the Ghost effect.
All 54 tests passed in that build.

## Cud Chew with Leppa Berry

In the [tests](../tests/battles/berries/leppa.rs), Farigiraf uses the last PP of Amnesia on turn 1.
Leppa Berry restores 10 PP on that turn.
[Cud Chew](https://bulbapedia.bulbagarden.net/wiki/Cud_Chew_(Ability)#Effect) must repeat the recovery at the end of turn 2.
The [game rule](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/CHANGELOG.md#L151) skips moves with full PP.
Agility has one PP Up and a maximum of 36 PP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Agility needs 1 PP. | Agility has 36 PP on turn 2. | Agility keeps 35 PP on turn 2. It has 36 PP on turn 3. | [18e2f134][game-18e2f134] <!-- test berries::leppa::player_reuse_reaches_the_maximum_for_an_earlier_move --> <!-- observed 35, expected 36 --> |
| Player. Splash and Agility have full PP. | Amnesia has 20 PP on turn 2. | Amnesia keeps 10 PP on turn 2. It has 20 PP on turn 3. | [18e2f134][game-18e2f134] <!-- test berries::leppa::player_reuse_skips_two_full_moves --> <!-- observed 10, expected 20 --> |
| Player. Agility has 12 PP. | Agility has 22 PP on turn 2. | Agility keeps 12 PP on turn 2. It has 22 PP on turn 3. | [18e2f134][game-18e2f134] <!-- test berries::leppa::player_reuse_restores_at_most_ten_for_an_earlier_move --> <!-- observed 12, expected 22 --> |
| Opponent. Agility needs 1 PP. | Agility has 36 PP on turn 2. | Agility keeps 35 PP on turn 2. It has 36 PP on turn 3. | [18e2f134][game-18e2f134] <!-- test berries::leppa::opponent_reuse_reaches_the_maximum_for_an_earlier_move --> <!-- observed 35, expected 36 --> |
| Opponent. Splash and Agility have full PP. | Amnesia has 20 PP on turn 2. | Amnesia keeps 10 PP on turn 2. It has 20 PP on turn 3. | [18e2f134][game-18e2f134] <!-- test berries::leppa::opponent_reuse_skips_two_full_moves --> <!-- observed 10, expected 20 --> |
| Opponent. Agility has 12 PP. | Agility has 22 PP on turn 2. | Agility keeps 12 PP on turn 2. It has 22 PP on turn 3. | [18e2f134][game-18e2f134] <!-- test berries::leppa::opponent_reuse_restores_at_most_ten_for_an_earlier_move --> <!-- observed 12, expected 22 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Farigiraf has Sap Sipper. | The first recovery gives Amnesia 10 PP. There is no second recovery. |
| Bug Bite takes a Leppa Berry. Agility has 35 PP. | Agility gains 1 PP and keeps the PP Up. |
| Bug Bite takes a Leppa Berry. The first two moves have full PP. | Bug Bite gains 10 PP. |

The [end of the turn](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L67-L72) processes the ability before Leppa Berry.
The [timer](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L1389-L1407) starts one turn late.
A comparison build processed Leppa Berry before the ability.
All 44 new tests and 18 initial Leppa Berry tests passed in that build.

## Enigma Berry at zero HP

In the [tests](../tests/battles/berries/enigma.rs), the first name in each row identifies the attacker.
Eevee has a maximum of 130 HP.
An [Enigma Berry](https://bulbapedia.bulbagarden.net/wiki/Enigma_Berry#Effect) can restore one quarter of that amount after a super effective hit.
The [independent item rule](https://github.com/smogon/pokemon-showdown/blob/master/sim/pokemon.ts#L1681-L1684) prevents a Pokémon with 0 HP from eating this Berry.
The hit record shows 0 HP and no survival effect in each failure.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew uses Brick Break. Eevee has 80 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [18e2f134][game-18e2f134] <!-- test berries::enigma::player_a_knockout_cannot_consume_the_berry --> <!-- observed 32, expected 0 --> |
| Player. Aerodactyl uses Brick Break. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [18e2f134][game-18e2f134] <!-- test berries::enigma::player_a_lethal_physical_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |
| Player. Aerodactyl uses Aura Sphere. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [18e2f134][game-18e2f134] <!-- test berries::enigma::player_a_lethal_special_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |
| Opponent. Mew uses Brick Break. Eevee has 80 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [18e2f134][game-18e2f134] <!-- test berries::enigma::opponent_a_knockout_cannot_consume_the_berry --> <!-- observed 32, expected 0 --> |
| Opponent. Aerodactyl uses Brick Break. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [18e2f134][game-18e2f134] <!-- test berries::enigma::opponent_a_lethal_physical_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |
| Opponent. Aerodactyl uses Aura Sphere. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [18e2f134][game-18e2f134] <!-- test berries::enigma::opponent_a_lethal_special_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Eevee uses Endure against Brick Break. | Eevee survives with 1 HP. The Berry restores 32 HP. |
| Eevee uses Protect against Brick Break. | Eevee keeps 80 HP and the Berry. |
| Tackle removes the last HP. | Eevee stays at 0 HP and keeps the Berry. |
| The attacker has Unnerve. Brick Break removes the last HP. | Eevee stays at 0 HP and keeps the Berry. |

The [item routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L1894-L1921) checks for full HP.
It has no check for 0 HP.
In the Mew tests, Eevee can still use Splash after recovery.
A comparison build skipped this routine at 0 HP.
All 34 new tests and 6 initial Enigma Berry tests passed in that build.

## Defense Berries behind a substitute

The [tests](../tests/battles/berries/defense.rs) use [Kee Berry](https://bulbapedia.bulbagarden.net/wiki/Kee_Berry#Effect) for Defense.
They use [Maranga Berry](https://bulbapedia.bulbagarden.net/wiki/Maranga_Berry#Effect) for Special Defense.
Each row names the holder's side.
The [independent simulator](https://github.com/pkmn/ps/tree/main/sim) (`@pkmn/sim` 0.11.3) gave the expected results for generations VI through IX.
Confirm the rule for Polished Crystal.
Psyduck makes a substitute on turn 1.
On turn 2, the hit record shows no HP loss for Psyduck.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Seismic Toss. The substitute remains. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::player_kee_stays_held_behind_an_intact_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Player. Seismic Toss. The substitute breaks. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::player_kee_stays_held_behind_a_broken_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Player. Night Shade. The substitute remains. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::player_maranga_stays_held_behind_an_intact_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |
| Player. Night Shade. The substitute breaks. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::player_maranga_stays_held_behind_a_broken_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |
| Opponent. Seismic Toss. The substitute remains. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::opponent_kee_stays_held_behind_an_intact_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Opponent. Seismic Toss. The substitute breaks. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::opponent_kee_stays_held_behind_a_broken_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Opponent. Night Shade. The substitute remains. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::opponent_maranga_stays_held_behind_an_intact_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |
| Opponent. Night Shade. The substitute breaks. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::opponent_maranga_stays_held_behind_a_broken_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Seismic Toss hits Snorlax directly. | Kee Berry raises Defense to +1. |
| Dragon Rage hits Snorlax directly. | Maranga Berry raises Special Defense to +1. |
| Eevee uses Protect. | The item stays with Eevee. No stat changes. |

The [item check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3805-L3827) tests the move category.
It does not check which target took the hit.
The [separate limit tests](failure-audit.md#berry-correction) check a direct hit with and without Contrary.
See the [local check](#contrary-at-the-upper-defense-limit) for both causes.

## Bug Bite against a substitute

In the [tests](../tests/battles/berries/bug_bite.rs), Golbat has Inner Focus and 20 HP.
Snorlax makes a substitute on turn 1.
The hit record for turn 2 shows that the substitute took the hit.
[Bug Bite](https://bulbapedia.bulbagarden.net/wiki/Bug_Bite_(move)#Effect) must leave the Berry with Snorlax in this case.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Level 20 Golbat. The substitute remains. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [18e2f134][game-18e2f134] <!-- test berries::bug_bite::player_an_intact_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |
| Player. Level 90 Golbat. The substitute breaks. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [18e2f134][game-18e2f134] <!-- test berries::bug_bite::player_a_broken_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |
| Opponent. Level 20 Golbat. The substitute remains. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [18e2f134][game-18e2f134] <!-- test berries::bug_bite::opponent_an_intact_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |
| Opponent. Level 90 Golbat. The substitute breaks. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [18e2f134][game-18e2f134] <!-- test berries::bug_bite::opponent_a_broken_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Golbat has Infiltrator. | Golbat hits Snorlax directly and has 30 HP. The substitute remains. |
| Snorlax uses Protect. | Snorlax keeps the Oran Berry. Mew keeps 50 HP. |
| Mew misses. | Snorlax keeps the Oran Berry. Mew keeps 50 HP. |
| Mew hits Snorlax directly. | Mew consumes the Oran Berry and has 60 HP. |

The [move script](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L1276-L1299) checks the item before and after damage.
The [item routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/bug_bite.asm#L1-L43) has no check for a substitute.
A comparison build checked for a substitute before damage and checked the hit record after damage.
All 110 new tests and 4 initial tests passed in that build.

## Pickup after the turn of use

In the [tests](../tests/battles/berries/pickup.rs), Teddiursa has Pickup.
The other side uses an Oran Berry on turn 1.
[Pickup](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#In_battle) can collect the Berry only on the turn of use.
The [independent simulator](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L3239-L3252) gave the expected result in generations VII through IX.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew used Belly Drum. Teddiursa enters on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [18e2f134][game-18e2f134] <!-- test berries::pickup::player_a_new_user_cannot_collect_from_the_previous_turn --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |
| Player. Eevee removes Metal Coat with Knock Off on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [18e2f134][game-18e2f134] <!-- test berries::pickup::player_a_free_slot_one_turn_late_does_not_allow_pickup --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |
| Opponent. Mew used Belly Drum. Teddiursa enters on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [18e2f134][game-18e2f134] <!-- test berries::pickup::opponent_a_new_user_cannot_collect_from_the_previous_turn --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |
| Opponent. Eevee removes Metal Coat with Knock Off on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [18e2f134][game-18e2f134] <!-- test berries::pickup::opponent_a_free_slot_one_turn_late_does_not_allow_pickup --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Teddiursa enters on the turn that Mew uses Belly Drum. | Teddiursa gets the Oran Berry. |
| Teddiursa keeps Metal Coat. | Teddiursa cannot collect the Berry. |
| Teddiursa has Quick Feet. | Teddiursa gets no item after Knock Off. |
| Harvest fails on the first turn. The next roll succeeds. | Harvest restores the Berry on turn 2. |

[Pickup](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L1469-L1508) reads the [item record](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/battle.asm#L324-L343) for the other Pokémon.
The record can contain an item from an earlier turn.
A comparison build checked the turn of use for Pickup only.
All 54 Pickup tests and 52 Harvest tests passed in that build.

## Explosion after Unnerve ends

In the [two-turn test](../tests/battles/berries/explosion.rs), [Mew](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/pokemon/base_stats/mew.asm#L21) and [Ekans](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/pokemon/base_stats/ekans.asm) start at level 50 with full HP and no items.
Ekans has Unnerve.
The first name in each row identifies the side that uses Explosion.

1. Use Skill Swap with Mew and Sunny Day with Ekans.
2. Check that Mew has Unnerve.
3. Use [Explosion](https://bulbapedia.bulbagarden.net/wiki/Explosion_(move)#Effect) with Mew and Rain Dance with Ekans.
4. Check the HP of both Pokémon.

Mew faints in all cases.
In the two-turn test, the hit record shows Rain Dance against Mew at 0 HP.
Ekans keeps all 110 HP.
The longer tests use Seismic Toss to check the effect of an Oran Berry.
The [separate item tests](../tests/battles/berries/unnerve.rs) give Aerodactyl Explosion directly.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew moves first. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::player_faster_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Player. Mew has −2 Speed and moves second. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::player_slower_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Player. Mew moves first. Ekans has 50 HP and no item. | The target has 0 HP after Explosion. | The target keeps 50 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::player_faster_mew_with_unnerve_damages_a_target_without_a_berry --> <!-- observed 50, expected 0 --> |
| Player. Ekans recovers to 60 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 60 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::player_faster_mew_with_unnerve_damages_the_berry_holder --> <!-- observed 60, expected 0 --> |
| Player. Ekans uses Endure and recovers to 60 HP. | The target has 1 HP after Explosion. | The target keeps 60 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::player_faster_mew_with_unnerve_respects_endure --> <!-- observed 60, expected 1 --> |
| Opponent. Eevee recovers to 70 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 70 HP. | [18e2f134][game-18e2f134] <!-- test berries::unnerve::player_explosion_releases_oran_before_lethal_damage --> <!-- observed 70, expected 0 --> |
| Opponent. Eevee uses Endure and recovers to 70 HP. | The target has 1 HP after Explosion. | The target keeps 70 HP. | [18e2f134][game-18e2f134] <!-- test berries::unnerve::player_explosion_releases_oran_before_endure_takes_damage --> <!-- observed 70, expected 1 --> |
| Opponent. Mew moves first. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Opponent. Mew has −2 Speed and moves second. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::opponent_slower_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Opponent. Mew moves first. Ekans has 50 HP and no item. | The target has 0 HP after Explosion. | The target keeps 50 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_damages_a_target_without_a_berry --> <!-- observed 50, expected 0 --> |
| Opponent. Ekans recovers to 60 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 60 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_damages_the_berry_holder --> <!-- observed 60, expected 0 --> |
| Opponent. Ekans uses Endure and recovers to 60 HP. | The target has 1 HP after Explosion. | The target keeps 60 HP. | [18e2f134][game-18e2f134] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_respects_endure --> <!-- observed 60, expected 1 --> |
| Player. Eevee recovers to 70 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 70 HP. | [18e2f134][game-18e2f134] <!-- test berries::unnerve::opponent_explosion_releases_oran_before_lethal_damage --> <!-- observed 70, expected 0 --> |
| Player. Eevee uses Endure and recovers to 70 HP. | The target has 1 HP after Explosion. | The target keeps 70 HP. | [18e2f134][game-18e2f134] <!-- test berries::unnerve::opponent_explosion_releases_oran_before_endure_takes_damage --> <!-- observed 70, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew takes Shed Skin from Ekans. | Explosion removes all 110 HP of Ekans. |
| Mew takes Unnerve from Persian, which has higher Speed before stat changes. | Explosion causes a knockout. Endure leaves 1 HP. |
| Ekans uses Protect. | Ekans keeps the HP that the Oran Berry restored. |
| Aerodactyl faints from Dragon Rage. | Unnerve ends. Eevee can use its Berry. |

The [Explosion routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/explosion.asm#L12-L35) sets the user's HP to 0 before it checks the items.
The [item check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L1012-L1026) changes the active side.
The [Speed routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L348-L374) ignores stat changes after a knockout.
This explains why a lower Speed stage on Mew does not prevent the failure.

A comparison build restored the side that used Explosion after the item checks.
All 40 Skill Swap tests and 50 Unnerve tests passed in that build.

## Unburden after item loss

In the [tests](../tests/battles/ownership/unburden.rs), the first name identifies Hitmonlee's side.
Hitmonlee has 107 Speed.
The [game description](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/abilities/descriptions.asm#L530-L533) specifies a Speed increase after item loss.
[Unburden](https://bulbapedia.bulbagarden.net/wiki/Unburden_(Ability)#Effect) doubles Speed until the user gets another item, leaves the field, or loses the ability.
The tests check the item in both the active record and the party before they check Speed.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Knock Off removes Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_knock_off_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Mew uses Thief to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_thief_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Mew uses Trick to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_trick_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Hitmonlee gives Metal Coat to Mew with Trick. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_giving_an_item_with_trick_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Sneasel takes Metal Coat with Pickpocket. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_pickpocket_doubles_the_attackers_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Knock Off removes Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_knock_off_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Mew uses Thief to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_thief_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Mew uses Trick to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_trick_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Hitmonlee gives Metal Coat to Mew with Trick. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_giving_an_item_with_trick_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Sneasel takes Metal Coat with Pickpocket. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_pickpocket_doubles_the_attackers_speed --> <!-- observed 107, expected 214 --> |
| Player. Knock Off removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_knock_off_changes_next_turn_order_with_unburden --> <!-- observed Opponent, expected Player --> |
| Player. Thief removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_thief_changes_next_turn_order_with_unburden --> <!-- observed Opponent, expected Player --> |
| Opponent. Knock Off removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_knock_off_changes_next_turn_order_with_unburden --> <!-- observed Player, expected Opponent --> |
| Opponent. Thief removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_thief_changes_next_turn_order_with_unburden --> <!-- observed Player, expected Opponent --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Hitmonlee uses an Oran Berry or White Herb. | Speed increases to 214. |
| A hit breaks Air Balloon. | Speed increases to 214. |
| Bug Bite takes the Oran Berry. | Speed increases to 214. |
| Mew exchanges two held items with Trick. | Speed stays at 107. |
| Hitmonlee has Limber. | Speed stays at 107 after item loss. |

The [item consumption routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3155-L3165) sets the Unburden flag.
The [Speed routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L1205-L1212) checks that flag.
The other paths remove the item without the flag change.
A comparison build updated Unburden after successful transfers and item removal.
All 78 new tests and 15 initial tests passed in that build.

## Unburden after item receipt

In the [tests](../tests/battles/ownership/unburden.rs), the first name identifies Hitmonlee's side.
Hitmonlee uses an Oran Berry on turn 1.
Its Speed increases from 107 to 214.
Hitmonlee moves first on turn 2.
After it gets Metal Coat, [Unburden](https://bulbapedia.bulbagarden.net/wiki/Unburden_(Ability)#Effect) must stop.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Hitmonlee uses Thief. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_thief_cancels_the_boost_after_receipt --> <!-- observed 214, expected 107 --> |
| Player. Hitmonlee uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_using_trick_to_take_an_item_cancels_the_boost --> <!-- observed 214, expected 107 --> |
| Player. Mew uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::player_receiving_an_item_via_trick_cancels_the_boost --> <!-- observed 214, expected 107 --> |
| Opponent. Hitmonlee uses Thief. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_thief_cancels_the_boost_after_receipt --> <!-- observed 214, expected 107 --> |
| Opponent. Hitmonlee uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_using_trick_to_take_an_item_cancels_the_boost --> <!-- observed 214, expected 107 --> |
| Opponent. Mew uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [18e2f134][game-18e2f134] <!-- test ownership::unburden::opponent_receiving_an_item_via_trick_cancels_the_boost --> <!-- observed 214, expected 107 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Hitmonlee keeps the empty slot. | Speed stays at 214. |
| Hitmonlee leaves the field and returns. | Speed returns to 107. |
| Hitmonlee starts without an item and gets Metal Coat. | Speed stays at 107. |

The [Thief](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/thief.asm#L16-L51) and [Trick](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/trick.asm#L23-L48) routines change the item.
The Speed flag stays set.
A comparison build updated Unburden after successful transfers and item removal.
All 78 new tests and 15 initial tests passed in that build.

## Item loss through a substitute

In the [tests](../tests/battles/ownership/substitute.rs), Golbat attacks a substitute on turn 2.
Each row names the side that uses Golbat.
[Knock Off](https://bulbapedia.bulbagarden.net/wiki/Knock_Off_(move)#Effect) and [Thief](https://bulbapedia.bulbagarden.net/wiki/Thief_(move)#Effect) require a hit on the holder.
[Pickpocket](https://bulbapedia.bulbagarden.net/wiki/Pickpocket_(Ability)#Effect) requires contact with Sneasel.
The hit record shows that the substitute took all the damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Knock Off breaks the substitute. | Snorlax keeps Metal Coat. | Snorlax loses Metal Coat. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::player_knock_off_is_blocked_when_the_substitute_breaks --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Player. Thief breaks the substitute. | Golbat has no item. Snorlax keeps Metal Coat. | Golbat takes Metal Coat. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::player_thief_is_blocked_when_the_substitute_breaks --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Player. The substitute survives Tackle. | Golbat keeps Metal Coat. | Sneasel takes Metal Coat with Pickpocket. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::player_pickpocket_is_blocked_by_an_intact_substitute --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Player. Tackle breaks the substitute. | Golbat keeps Metal Coat. | Sneasel takes Metal Coat with Pickpocket. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::player_pickpocket_is_blocked_when_the_substitute_breaks --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Opponent. Knock Off breaks the substitute. | Snorlax keeps Metal Coat. | Snorlax loses Metal Coat. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::opponent_knock_off_is_blocked_when_the_substitute_breaks --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Opponent. Thief breaks the substitute. | Golbat has no item. Snorlax keeps Metal Coat. | Golbat takes Metal Coat. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::opponent_thief_is_blocked_when_the_substitute_breaks --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Opponent. The substitute survives Tackle. | Golbat keeps Metal Coat. | Sneasel takes Metal Coat with Pickpocket. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::opponent_pickpocket_is_blocked_by_an_intact_substitute --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Opponent. Tackle breaks the substitute. | Golbat keeps Metal Coat. | Sneasel takes Metal Coat with Pickpocket. | [18e2f134][game-18e2f134] <!-- test ownership::substitute::opponent_pickpocket_is_blocked_when_the_substitute_breaks --> <!-- observed NO_ITEM, expected METAL_COAT --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The substitute survives Thief or Knock Off. | Snorlax keeps Metal Coat. |
| Golbat uses Trick against the substitute. | Both sides keep their items. |
| Golbat has Infiltrator. | Each test gives the same result as a direct hit. |
| Golbat uses Tackle without a substitute. | Pickpocket gives Metal Coat to Sneasel. |

The [change log](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/CHANGELOG.md#L642) mentions a correction for Knock Off and Substitute.
The [Knock Off routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/knock_off.asm#L1-L20) checks for a substitute after damage.
The [Thief routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/thief.asm#L1-L16) also checks the current substitute.
A comparison build checked the original hit before each item change.
All 30 new tests and 12 initial tests passed in that build.

## Armor Suit on ordinary Mewtwo

The [item rule](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1411-L1421) protects Armor Suit if either Pokémon is Mewtwo.
The [tests](../tests/battles/ownership/armor_suit.rs) use Trick to check the item and the form after a wild battle.
The Thief and Knock Off tests assign the moves directly to isolate the species check.

To repeat the first failure, use Alakazam with Armor Suit and ordinary Mewtwo without an item.

1. Start a battle with a wild Magikarp that has no item.
2. Use Trick to give Armor Suit to Magikarp.
3. Switch to Mewtwo.
4. Use Trick again.
5. Run from the battle.
6. Check the item and the form of Mewtwo in the party.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Mewtwo uses Trick on wild Magikarp. The player runs. | Mewtwo leaves without an item. | Ordinary Mewtwo leaves with Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::plain_mewtwo_cannot_take_the_suit_via_wild_magikarp --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Mewtwo uses Trick on a wild Mew that holds Armor Suit. | Mewtwo leaves with Metal Coat. | Ordinary Mewtwo leaves with Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::plain_mewtwo_cannot_leave_a_wild_battle_with_the_suit --> <!-- observed ARMOR_SUIT, expected METAL_COAT --> |
| Player. Mew offers Armor Suit to Mewtwo with Trick. | Mew keeps Armor Suit. | Mew gets Metal Coat. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::player_mew_cannot_give_the_suit_to_plain_mewtwo --> <!-- observed METAL_COAT, expected ARMOR_SUIT --> |
| Opponent. Mew offers Armor Suit to Mewtwo with Trick. | Mew keeps Armor Suit. | Mew gets Metal Coat. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::opponent_mew_cannot_give_the_suit_to_plain_mewtwo --> <!-- observed METAL_COAT, expected ARMOR_SUIT --> |
| Player. Mewtwo uses Trick on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::player_trick_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Opponent. Mewtwo uses Trick on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::opponent_trick_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Player. Mewtwo uses Thief on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::player_thief_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Opponent. Mewtwo uses Thief on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::opponent_thief_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Player. Mewtwo uses Knock Off on Mew. | Mew keeps Armor Suit. | Mew loses Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::player_knock_off_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed NO_ITEM, expected ARMOR_SUIT --> |
| Opponent. Mewtwo uses Knock Off on Mew. | Mew keeps Armor Suit. | Mew loses Armor Suit. | [18e2f134][game-18e2f134] <!-- test ownership::armor_suit::opponent_knock_off_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed NO_ITEM, expected ARMOR_SUIT --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Kadabra takes the place of Mewtwo against Magikarp. | Kadabra leaves with Armor Suit. |
| Armored Mewtwo holds Armor Suit. | Trick, Thief, and Knock Off cannot remove Armor Suit. |
| Alakazam uses Trick or Thief on Mew. | Alakazam gets Armor Suit. |
| Alakazam uses Knock Off on Mew. | Mew loses Armor Suit. |

The [item table](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1473-L1475) specifies only the armored form.
A comparison build applied the rule to all forms of Mewtwo.
All 36 tests in this group and the four initial Armor Suit tests passed in that build.

## Berry use after Trick

The [Trick tests](../tests/battles/ownership/trick.rs) give a Berry to a Pokémon that can use it immediately.
The first column identifies the side that uses Trick.
The exchange succeeds in each case.
The next action can occur before the Berry takes effect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_taking_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |
| Opponent. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_taking_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |
| Player. Snorlax gets Sitrus at 117 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 58 HP. | Attack stays at 0. Snorlax recovers to 175 HP after the failure. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_sitrus_lets_snorlax_use_belly_drum_at_117_hp --> <!-- observed 0, expected 6 --> |
| Opponent. Snorlax gets Sitrus at 117 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 58 HP. | Attack stays at 0. Snorlax recovers to 175 HP after the failure. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_sitrus_lets_snorlax_use_belly_drum_at_117_hp --> <!-- observed 0, expected 6 --> |
| Player. Snorlax gets Oran at 108 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 1 HP. | Attack stays at 0. Snorlax recovers to 118 HP after the failure. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_oran_lets_snorlax_use_belly_drum_at_108_hp --> <!-- observed 0, expected 6 --> |
| Opponent. Snorlax gets Oran at 108 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 1 HP. | Attack stays at 0. Snorlax recovers to 118 HP after the failure. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_oran_lets_snorlax_use_belly_drum_at_108_hp --> <!-- observed 0, expected 6 --> |
| Player. Snorlax gets Chesto while asleep and tries to use Curse. | Snorlax wakes up and Attack reaches +1. | Snorlax misses its turn. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_chesto_wakes_snorlax_in_time_to_use_curse --> <!-- observed 0, expected 1 --> |
| Opponent. Snorlax gets Chesto while asleep and tries to use Curse. | Snorlax wakes up and Attack reaches +1. | Snorlax misses its turn. Attack stays at 0. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_chesto_wakes_snorlax_in_time_to_use_curse --> <!-- observed 0, expected 1 --> |
| Player. Eevee gets Rawst before Splash. | The burn clears before Splash. | Eevee still has a burn when it uses Splash. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_giving_rawst_cures_a_burn_before_splash --> <!-- observed Burn, expected Healthy --> |
| Opponent. Eevee gets Rawst before Splash. | The burn clears before Splash. | Eevee still has a burn when it uses Splash. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_giving_rawst_cures_a_burn_before_splash --> <!-- observed Burn, expected Healthy --> |
| Player. Snorlax gets Sitrus at 117 HP before Splash. | Snorlax has 175 HP before Splash. | Snorlax has 117 HP before Splash. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_giving_sitrus_at_half_hp_heals_before_splash --> <!-- observed 117, expected 175 --> |
| Opponent. Snorlax gets Sitrus at 117 HP before Splash. | Snorlax has 175 HP before Splash. | Snorlax has 117 HP before Splash. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_giving_sitrus_at_half_hp_heals_before_splash --> <!-- observed 117, expected 175 --> |
| Player. Mew takes Sitrus before Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_taking_sitrus_first_heals_at_half_hp --> <!-- observed 87, expected 130 --> |
| Opponent. Mew takes Sitrus before Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_taking_sitrus_first_heals_at_half_hp --> <!-- observed 87, expected 130 --> |
| Player. Mew takes Sitrus after Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [18e2f134][game-18e2f134] <!-- test ownership::trick::player_taking_sitrus_last_heals_at_half_hp --> <!-- observed 87, expected 130 --> |
| Opponent. Mew takes Sitrus after Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [18e2f134][game-18e2f134] <!-- test ownership::trick::opponent_taking_sitrus_last_heals_at_half_hp --> <!-- observed 87, expected 130 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew takes Metal Coat instead of Sitrus at 87 HP. | Seismic Toss causes Mew to faint. |
| Snorlax gets Metal Coat at 117 HP, then at 118 HP in a separate battle. | Belly Drum fails at 117 HP and succeeds at 118 HP. |
| Snorlax gets Oran at 107 HP. | Belly Drum fails. Even with Oran, Snorlax has only 117 HP. |
| Snorlax gets Rawst while asleep. | Snorlax stays asleep and misses its turn. |
| Mew takes Sitrus at 88 HP, or Snorlax gets Sitrus at 118 HP. | The new holder keeps the Berry. |

The [exchange routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/trick.asm#L39-L65) changes both item records.
The game checks the Berry [at the end of the turn](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L1012-L1024).
A comparison build checked the new items immediately after the exchange.
All 68 Trick tests in this group passed in that build.

## Berry use during Thief

The [Thief tests](../tests/battles/ownership/thief.rs) check two separate effects.
First, Thief can take an HP Berry before the target uses it.
Second, the new holder can use the Berry before the next move.
The first column identifies the side that uses Thief.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Grimer holds Oran. Thief takes 47 of its 124 HP. | Grimer has 77 HP. Mew takes Oran. | Grimer eats Oran and has 87 HP. Mew gets no item. | [18e2f134][game-18e2f134] <!-- test ownership::thief::player_thief_takes_oran_before_recovery --> <!-- observed 87, expected 77 --> |
| Opponent. Grimer holds Oran. Thief takes 47 of its 124 HP. | Grimer has 77 HP. Mew takes Oran. | Grimer eats Oran and has 87 HP. Mew gets no item. | [18e2f134][game-18e2f134] <!-- test ownership::thief::opponent_thief_takes_oran_before_recovery --> <!-- observed 87, expected 77 --> |
| Player. Mew takes Sitrus at 87 HP. | Mew has 130 HP before Splash. | Mew has 87 HP before Splash. | [18e2f134][game-18e2f134] <!-- test ownership::thief::player_stolen_sitrus_heals_at_half_hp_before_splash --> <!-- observed 87, expected 130 --> |
| Opponent. Mew takes Sitrus at 87 HP. | Mew has 130 HP before Splash. | Mew has 87 HP before Splash. | [18e2f134][game-18e2f134] <!-- test ownership::thief::opponent_stolen_sitrus_heals_at_half_hp_before_splash --> <!-- observed 87, expected 130 --> |
| Player. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [18e2f134][game-18e2f134] <!-- test ownership::thief::player_stolen_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |
| Opponent. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [18e2f134][game-18e2f134] <!-- test ownership::thief::opponent_stolen_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Grimer starts at 125 HP. | Grimer has 78 HP after the hit. Mew takes Oran. |
| Grimer starts at 124 HP and has Sticky Hold. | Grimer eats Oran and has 87 HP. |
| Mew holds Silk Scarf in a Trainer battle. | Grimer can eat Oran at 77 HP. |
| Mew takes Sitrus at 88 HP. | Mew keeps Sitrus. |
| Mew takes Metal Coat at 87 HP. | Seismic Toss causes Mew to faint. |

The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L1820-L1825) checks the target before the [theft command](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/moves/effects.asm#L1538-L1545).
A comparison build checked the new holder immediately after theft.
Four failures cleared. The two Oran checks still failed.
A second build also reserved the item before damage if the user could take it.
All 172 Thief, Trick, and wild item checks passed in the second build.

## Honey Gather at the level limits

The [Honey Gather tests](../tests/battles/post_battle/honey_gather.rs) put Teddiursa in the second party slot with no item.
Mew wins the battle. Teddiursa stays at its initial level.
Each check uses one of the 20 values from 0 to 19.
The [documented rule](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L2350-L2356) gives one successful value at levels 1 to 10.
Each subsequent group of ten levels adds one successful value.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Teddiursa is at level 1. The roll is 0. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_001_gets_honey_on_roll_0 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 11. The roll is 1. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_011_gets_honey_on_roll_1 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 21. The roll is 2. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_021_gets_honey_on_roll_2 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 31. The roll is 3. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_031_gets_honey_on_roll_3 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 41. The roll is 4. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_041_gets_honey_on_roll_4 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 51. The roll is 5. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_051_gets_honey_on_roll_5 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 61. The roll is 6. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_061_gets_honey_on_roll_6 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 71. The roll is 7. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_071_gets_honey_on_roll_7 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 81. The roll is 8. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_081_gets_honey_on_roll_8 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 91. The roll is 9. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_091_gets_honey_on_roll_9 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 100. The roll is 9. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [18e2f134][game-18e2f134] <!-- test post_battle::honey_gather::level_100_gets_honey_on_roll_9 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Level 2, roll 0. | Teddiursa gets Sweet Honey. |
| Level 11, roll 0. | Teddiursa gets Sweet Honey. |
| Level 13, roll 1. | Teddiursa gets Sweet Honey. |
| Level 91 or 100, roll 8. | Teddiursa gets Sweet Honey. |
| Level 91 or 100, roll 10. | The item slot stays empty. |

The [game](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L2357-L2371) adds 9 to the level.
It [divides](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/home/math.asm#L16-L28) the sum by the roll plus 1.
The comment specifies a minimum quotient of 10. The comparison requires 11.
At level 100, only nine of the 20 values succeed.
A comparison build used 10 as the minimum. All 66 Honey Gather checks passed in that build.

## Counter and Mirror Coat

The [tests](../tests/battles/counterattacks/substitute.rs) give Wobbuffet a substitute with 66 HP.
The side in each row is the side of Wobbuffet.
Wobbuffet keeps all 199 HP during the hit.
Only [direct damage](mechanics.md#counter-and-mirror-coat) to Wobbuffet can cause a return hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Counter after Seismic Toss at level 50. The substitute loses 50 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 100 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_counter_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 50. The substitute loses 50 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 100 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_counter_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Player. Counter after Seismic Toss at level 65. The substitute loses 65 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 130 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_counter_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 65. The substitute loses 65 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 130 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_counter_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Player. Counter after Seismic Toss at level 66. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_counter_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 66. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_counter_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Player. Counter after Seismic Toss at level 67. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_counter_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 67. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_counter_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 50. The substitute loses 50 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 100 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_mirror_coat_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 50. The substitute loses 50 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 100 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_mirror_coat_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 65. The substitute loses 65 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 130 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_mirror_coat_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 65. The substitute loses 65 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 130 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_mirror_coat_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 66. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_mirror_coat_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 66. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_mirror_coat_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 67. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::player_mirror_coat_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 67. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [18e2f134][game-18e2f134] <!-- test counterattacks::substitute::opponent_mirror_coat_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Seismic Toss or Night Shade at level 66 without a substitute | Wobbuffet loses 66 HP. The attacker loses 132 HP. |
| Crobat with Infiltrator at level 50 | Wobbuffet loses 50 HP. The substitute keeps 66 HP. Crobat loses 100 HP. |
| A substitute on the attacker | The substitute takes the return hit. Infiltrator on the user of the return move lets the hit go through. |

The [move routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2472-L2504) sets the damage category before the [substitute check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2654-L2656).
[Counter and Mirror Coat](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/counter.asm#L1-L25) use that category to permit the return hit.

**Independent comparison.** [@pkmn/sim 0.11.3](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3) gave the same results for generations VI through IX.
At levels 65, 66, and 67, a hit on the substitute gave 0 HP of return damage.
With Infiltrator, the return damage was 130, 132, and 134 HP.

**Other build.** A local copy of [8d20fd09][game-8d20fd09] omitted the category flag when the substitute took the hit.
All 194 tests for Counter and Mirror Coat passed on that copy.

## Contrary at the upper Defense limit

The [tests](../tests/battles/berries/defense.rs) use Shuckle with Contrary against Mew.
The side in each row identifies Shuckle.
The [Contrary rule](https://wiki.pokemonwiki.com/wiki/あまのじゃく) excludes both limits for [Kee Berry](https://wiki.pokemonwiki.com/wiki/アッキのみ) and [Maranga Berry](https://wiki.pokemonwiki.com/wiki/タラプのみ).
The [audit](failure-audit.md#berry-correction) explains the difference from the simulator.
Confirm that Polished Crystal uses this exception.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Contrary, Kee Berry, and Seismic Toss. | Defense stays at +6. Shuckle keeps Kee Berry. | Defense drops to +5. Shuckle uses Kee Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::player_kee_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, KEE_BERRY) --> |
| Opponent. Contrary, Kee Berry, and Seismic Toss. | Defense stays at +6. Shuckle keeps Kee Berry. | Defense drops to +5. Shuckle uses Kee Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::opponent_kee_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, KEE_BERRY) --> |
| Player. Contrary, Maranga Berry, and Dragon Rage. | Special Defense stays at +6. Shuckle keeps Maranga Berry. | Special Defense drops to +5. Shuckle uses Maranga Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::player_maranga_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, MARANGABERRY) --> |
| Opponent. Contrary, Maranga Berry, and Dragon Rage. | Special Defense stays at +6. Shuckle keeps Maranga Berry. | Special Defense drops to +5. Shuckle uses Maranga Berry. | [18e2f134][game-18e2f134] <!-- test berries::defense::opponent_maranga_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, MARANGABERRY) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Contrary at −6 | Shuckle keeps the Berry. The stat stays at −6. |
| Contrary at −5 or +5 | Shuckle uses the Berry. The stat drops to −6 or +4. |
| Solid Rock at +6 | Shuckle keeps the Berry. The stat stays at +6. |
| Solid Rock at +5 | Shuckle uses the Berry. The stat increases to +6. |

On the player side, the game shows `The Kee Berry lowered Shuckle's Defense!` or `The MarangaBerry lowered Shuckle's Sp.Def!`.
The [item routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L3805-L3827) tries to change the stat before it decides to use the Berry.

**Local check**

A separate build checked the target and the applicable stat before the item effect.
It kept the Berry if the substitute took the hit or if the stat was already at +6.
All 92 checks in [the defense group](../tests/battles/berries/defense.rs) passed on that build.
On the reference game, 80 passed and 12 failed.
The 12 failures include [eight substitute checks](#defense-berries-behind-a-substitute) and the four checks above.

## Gyro Ball power

The [tests](../tests/battles/moves/gyro_ball.rs) use two Mew at level 50. The attacker has 119 Attack. The target has 120 Defense.
The damage roll gives 100%. Neither hit is critical.
The [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/wiki/ジャイロボール) and [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Gyro_Ball_(move)#Effect) give the same calculation.
Multiply the target’s Speed by 25. Divide by the user’s Speed and discard the fraction.
Add one to the result. Limit the power to 150.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Both Speed values are 120. | Power 26 gives 13 HP of damage. The target keeps 162 HP. | The target loses 12 HP and keeps 163 HP. | [18e2f134][game-18e2f134] <!-- test moves::gyro_ball::equal_speed_gives_power_twenty_six --> <!-- observed 12, expected 13 --> |
| Agility increases the target’s Speed to 240. The user has 120 Speed. | Power 51 gives 24 HP of damage. The target keeps 151 HP. | The target loses 23 HP and keeps 152 HP. | [18e2f134][game-18e2f134] <!-- test moves::gyro_ball::twice_the_target_speed_gives_power_fifty_one --> <!-- observed 23, expected 24 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Equal Speed. Attack and Defense are both 120. | The target loses 13 HP. Powers 25 and 26 give the same result. |
| Double target Speed. Attack and Defense are both 120. | The target loses 24 HP. Powers 50 and 51 give the same result. |
| The target has more than six times the user’s Speed. | Damage agrees with the power limit of 150. |

The [game calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/gyro_ball.asm#L29-L63) uses the quotient without the increase.
[Pokémon Database](https://pokemondb.net/move/gyro-ball) also omits the increase in the displayed formula.
The [simulator](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3) gives powers 26 and 51 for generations IV through IX.

**Local check**

A separate build added one point before the limit.
All five tests passed on that build. The reference game did not change.

## Affection and survival priority

The [survival tests](../tests/battles/protection/survival.rs) use a level 5 Onix with 180 friendship and full HP.
Mew uses Dragon Rage. An affection roll of 1 can save Onix. A roll of 2 cannot.
Focus Band uses a roll from 0 to 99. A roll of 9 can save Onix. A roll of 10 cannot.

The [Japanese affection article](https://wiki.pokemonwiki.com/wiki/なかよし度) puts Endure, Sturdy, Focus Sash and Focus Band before affection.
The [game](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2656-L2705) checks affection after Endure and before the other three effects.
In each failure, Onix has 1 HP. The message identifies the effect that saved it.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Rock Head and Focus Sash. Affection roll 1. | The Sash saves Onix. The game consumes it and names it in the message. | Affection saves Onix. Onix keeps the Sash. | [18e2f134][game-18e2f134] <!-- test protection::survival::focus_sash_precedes_a_successful_affection_roll --> <!-- observed FOCUS_SASH, expected NO_ITEM --> |
| Rock Head and Focus Band. Band roll 9 and affection roll 1. | The game names Focus Band. Onix keeps the item. | The game shows the affection message. Onix keeps the Band. | [18e2f134][game-18e2f134] <!-- test protection::survival::focus_band_precedes_a_successful_affection_roll --> <!-- observed missing message "Onix hung on with Focus Band!" in [ --> |
| Sturdy without an item. Affection roll 1. | The game reports that Onix endured the hit. | The game shows the affection message. | [18e2f134][game-18e2f134] <!-- test protection::survival::sturdy_precedes_a_successful_affection_roll --> <!-- observed missing message "Onix endured the hit!" in [ --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use affection roll 2 with each of the same three effects. | The Sash, the Band or Sturdy saves Onix and gives the correct message. |
| Use Band roll 10 and affection roll 1. | Affection saves Onix. The game skips the check for Focus Band. |
| Use Band roll 10 and affection roll 2. | Onix faints. |
| Use Endure with a Focus Sash. | Endure saves Onix and the Sash stays with it. |

The reference game passed 46 of 49 [survival tests](../tests/battles/protection/survival.rs).
It now checks Sturdy before the Focus items.

## Binding after the target uses Baton Pass

In the [binding tests](../tests/battles/switches/traps.rs), Snorlax holds Grip Claw.
It traps Eevee on turn 1. Eevee uses Baton Pass on turn 2. Mew enters at full HP.
Check the ability to switch and the HP loss in separate battles.

The [Japanese binding article](https://wiki.pokemonwiki.com/wiki/バインド) and [Baton Pass table](https://wiki.pokemonwiki.com/wiki/バトンタッチ) exclude binding from the effects that transfer.
[Crystal](https://github.com/pret/pokecrystal/blob/cd787f948bdf0d9b3ecf63912e98511fe5c96d66/engine/battle/move_effects/baton_pass.asm#L154-L162) clears the two binding counters.
[Emerald](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/battle_main.c#L3173-L3176) excludes the binding flag from the effects that transfer.
The [Polished Crystal switch routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L1206-L1238) skips the usual reset on Baton Pass.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player uses Baton Pass after Wrap. Check the next switch. | Mew can switch out. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_baton_pass_frees_the_reserve_from_wrap --> <!-- observed false, expected true --> |
| The player uses Baton Pass after Wrap. Check the HP loss. | Mew stays at 175 HP. | Mew loses 29 HP and has 146 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_wrap_damage_ends_when_the_target_uses_baton_pass --> <!-- observed 29, expected 0 --> |
| The player uses Baton Pass after Fire Spin. Check the next switch. | Mew can switch out. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_baton_pass_frees_the_reserve_from_fire_spin --> <!-- observed false, expected true --> |
| The player uses Baton Pass after Fire Spin. Check the HP loss. | Mew stays at 175 HP. | Mew loses 29 HP and has 146 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_fire_spin_damage_ends_when_the_target_uses_baton_pass --> <!-- observed 29, expected 0 --> |
| The player uses Baton Pass after Whirlpool. Check the next switch. | Mew can switch out. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_baton_pass_frees_the_reserve_from_whirlpool --> <!-- observed false, expected true --> |
| The player uses Baton Pass after Whirlpool. Check the HP loss. | Mew stays at 175 HP. | Mew loses 29 HP and has 146 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::player_whirlpool_damage_ends_when_the_target_uses_baton_pass --> <!-- observed 29, expected 0 --> |
| The opponent uses Baton Pass after Wrap. Check the next switch. | Mew can switch out. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::opponent_baton_pass_frees_the_reserve_from_wrap --> <!-- observed false, expected true --> |
| The opponent uses Baton Pass after Wrap. Check the HP loss. | Mew stays at 175 HP. | Mew loses 29 HP and has 146 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::opponent_wrap_damage_ends_when_the_target_uses_baton_pass --> <!-- observed 29, expected 0 --> |
| The opponent uses Baton Pass after Fire Spin. Check the next switch. | Mew can switch out. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::opponent_baton_pass_frees_the_reserve_from_fire_spin --> <!-- observed false, expected true --> |
| The opponent uses Baton Pass after Fire Spin. Check the HP loss. | Mew stays at 175 HP. | Mew loses 29 HP and has 146 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::opponent_fire_spin_damage_ends_when_the_target_uses_baton_pass --> <!-- observed 29, expected 0 --> |
| The opponent uses Baton Pass after Whirlpool. Check the next switch. | Mew can switch out. | The game refuses the switch. | [18e2f134][game-18e2f134] <!-- test switches::traps::opponent_baton_pass_frees_the_reserve_from_whirlpool --> <!-- observed false, expected true --> |
| The opponent uses Baton Pass after Whirlpool. Check the HP loss. | Mew stays at 175 HP. | Mew loses 29 HP and has 146 HP. | [18e2f134][game-18e2f134] <!-- test switches::traps::opponent_whirlpool_damage_ends_when_the_target_uses_baton_pass --> <!-- observed 29, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The trapped member stays. | The trap blocks a normal switch. |
| The trapped member uses U-turn. | The replacement can switch and takes no binding damage. |
| The trapped member uses Volt Switch. | The replacement can switch. |
| The other side uses Mean Look. The target uses Baton Pass. | Mean Look still blocks the next switch. It has a different [generation rule](https://wiki.pokemonwiki.com/wiki/にげられない). |

The separate [source tests](#a-trap-after-the-opponent-leaves) check the opposite direction.
The [damage calculation](#binding-damage) also affects the HP loss.
A copy of [18e2f134][game-18e2f134] with only the two binding routine corrections still gave Mew 21 HP of damage.
Mew must lose 0 HP when the target leaves.

## Moxie after Future Sight

**This is a comparison with Scarlet and Violet. The rule for Polished Crystal needs confirmation.**
In the [tests](../tests/battles/end_turn/future_sight.rs), Gyarados stays on the field.
Its Future Sight causes Snorlax to faint on turn 3. A reserve can enter the battle.
[SV entry 393](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A394:I394) reports no Moxie activation. The entry does not give the party positions.
The tests apply that result to the original attacker.

The [Sword and Shield results](https://www.smogon.com/forums/threads/sword-shield-battle-mechanics-research.3655528/page-57) distinguish the attacker from its replacement.
The [みらいよち](https://wiki.pokemonwiki.com/wiki/みらいよち) article, revision 710139, lists Moxie as active for the original attacker on the field.
Polished Crystal [changed Future Sight in 2019](https://github.com/Rangi42/polishedcrystal/commit/7232b17af22ece16e1a15e246cc802670321a08b).
Its [ability check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/abilities.asm#L587-L601) agrees with the Sword and Shield result.
These two differences do not establish a fault in Polished Crystal.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Gyarados uses Future Sight. | Attack stays at stage 0. | Moxie raises Attack to stage +1. | [18e2f134][game-18e2f134] <!-- test end_turn::future_sight::player_sv_future_sight_knockout_does_not_activate_moxie --> <!-- observed 1, expected 0 --> |
| Opponent Gyarados uses Future Sight. | Attack stays at stage 0. | Moxie raises Attack to stage +1. | [18e2f134][game-18e2f134] <!-- test end_turn::future_sight::opponent_sv_future_sight_knockout_does_not_activate_moxie --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gyarados uses Swift. Snorlax faints. | Moxie raises Attack to stage +1. |
| Mew uses Future Sight. Gyarados enters before the hit. | The replacement stays at stage 0. |
| Gyarados uses Future Sight. A second Gyarados enters before the hit. | The second Gyarados stays at stage 0. |

## Life Orb damage at the maximum roll

**This is a comparison of two damage calculations.**
In [these tests](../tests/battles/damage/life_orb.rs), the two Mew are at level 50.
The applicable attack and defense stats are both 120. Move power is 40.
There is no type bonus and no critical hit.

The [standard calculation](https://wiki.pokemonwiki.com/wiki/ダメージ), revision 731294, gives 19 HP before the roll.
At 100%, multiply 19 by 5324/4096. Round the result to 25 HP.
The [game calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4356-L4383) applies a factor of 13/10 before it adds 2.
The difference is one HP in these cases. The recoil is a separate effect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Mew uses Tackle at 100%. | 25 HP of damage. | 24 HP of damage. | [18e2f134][game-18e2f134] <!-- test damage::life_orb::player_life_orb_at_full_damage_with_tackle --> <!-- observed 24, expected 25 --> |
| Player Mew uses Water Gun at 100%. | 25 HP of damage. | 24 HP of damage. | [18e2f134][game-18e2f134] <!-- test damage::life_orb::player_life_orb_at_full_damage_with_water_gun --> <!-- observed 24, expected 25 --> |
| Opponent Mew uses Tackle at 100%. | 25 HP of damage. | 24 HP of damage. | [18e2f134][game-18e2f134] <!-- test damage::life_orb::opponent_life_orb_at_full_damage_with_tackle --> <!-- observed 24, expected 25 --> |
| Opponent Mew uses Water Gun at 100%. | 25 HP of damage. | 24 HP of damage. | [18e2f134][game-18e2f134] <!-- test damage::life_orb::opponent_life_orb_at_full_damage_with_water_gun --> <!-- observed 24, expected 25 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Life Orb at 99% | The roll gives 18 HP before the final multiplier. Both moves take 23 HP. |
| No item at 100% | Both moves take 19 HP. |
| No item at 99% | Both moves take 18 HP. |

## Magic Bounce and Spikes

In the [tests](../tests/battles/protection/magic_bounce.rs), Espeon has Magic Bounce.
Eevee uses Spikes with 3 PP. The side in the first column has Espeon.
The [ability](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/magic_bounce.asm) activates three times.
The game then reports that the move has no PP.
The same sequence occurs with [Growl](#magic-bounce).

[SV entry 310](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A311:I311) gives the rule for a hazard against Protect.
[SV entry 115](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A116:I116) gives the different result for a move that targets one Pokémon.
[SV entry 207](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A208:I208) covers the first turn of Fly.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Espeon uses Protect. | One layer on Eevee’s side only. | No layers on either side. | [18e2f134][game-18e2f134] <!-- test protection::magic_bounce::player_protect_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |
| Player Espeon uses Splash. | One layer on Eevee’s side only. | No layers on either side. | [18e2f134][game-18e2f134] <!-- test protection::magic_bounce::player_splash_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |
| Opponent Espeon uses Protect. | One layer on Eevee’s side only. | No layers on either side. | [18e2f134][game-18e2f134] <!-- test protection::magic_bounce::opponent_protect_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |
| Opponent Espeon uses Splash. | One layer on Eevee’s side only. | No layers on either side. | [18e2f134][game-18e2f134] <!-- test protection::magic_bounce::opponent_splash_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Espeon uses Fly before Spikes. | Magic Bounce does not activate. One layer goes on Espeon’s side. |
| Espeon uses Protect before Growl. | No reflection occurs. Neither Attack stat changes. |
| Espeon has Synchronize and uses Protect before Spikes. | One layer goes on Espeon’s side. |

An isolated build executed the reflected move before it restored the original move.
All 26 checks for the ability message, the hazard and Growl passed in that build.
Another 26 checks for Magic Bounce, Growl, Spikes and Toxic Spikes also passed.

## A second Leech Seed message

In the [tests](../tests/battles/messages/leech_seed.rs), Machop has No Guard.
The first Leech Seed succeeds. The second use has the same target.
The [やどりぎのタネ](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ) article, revision 737429, distinguishes a failed move from immunity.
[SV entry 397](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A398:I398) gives the two messages.
The [game code](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/leech_seed.asm#L1-L26) sends the existing seed and a miss to the same message.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Machop uses Leech Seed again. | `But it failed!` | `Foe Snorlax evaded the attack!` | [18e2f134][game-18e2f134] <!-- test messages::leech_seed::player_a_second_seed_has_the_failure_message --> <!-- observed missing message "But it failed!" in [ --> |
| Opponent Machop uses Leech Seed again. | `But it failed!` | `Snorlax evaded the attack!` | [18e2f134][game-18e2f134] <!-- test messages::leech_seed::opponent_a_second_seed_has_the_failure_message --> <!-- observed missing message "But it failed!" in [ --> |

| Control that passed | Expected and actual result |
| --- | --- |
| First use on Snorlax | The seed takes effect. Neither failure message appears. |
| First use on Oddish | The message identifies immunity. Oddish has no seed. |

An isolated build selected the failure message for a target that already had a seed.
All six message checks passed in that build.

## Transform and target selection

The [Transform tests](../tests/battles/copying/transform.rs) use the generation V and later rules for a second copy.
The [へんしん article](https://wiki.pokemonwiki.com/wiki/へんしん), revision 711340, permits a second copy through generation IV.
From generation VI, [Infiltrator](https://wiki.pokemonwiki.com/wiki/すりぬけ) cannot bypass a substitute for Transform.
The [English reference](https://bulbapedia.bulbagarden.net/wiki/Infiltrator) gives the same exception.
[No Guard](https://wiki.pokemonwiki.com/wiki/ノーガード) on either side permits a hit during Fly or Dig.

Mew can [learn Transform](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/pokemon/evos_attacks.asm#L3282-L3286) and [use Skill Swap](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/pokemon/base_stats/mew.asm#L21).
It takes Infiltrator from Crobat or No Guard from Machamp.
Raichu has No Guard in the Dig test.
[Game commit a6e92229](https://github.com/Rangi42/polishedcrystal/commit/a6e92229147cc3db7c81168abb892cdac9e94ad2) added the Infiltrator exception to Transform.
Confirm the intended rules before a change to the game.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Crobat uses Substitute after Skill Swap. | Mew cannot copy Crobat. | Mew copies Crobat. | [18e2f134][game-18e2f134] <!-- test copying::transform::player_infiltrator_cannot_copy_a_target_behind_a_substitute --> <!-- observed true, expected false --> |
| Opponent. Crobat uses Substitute after Skill Swap. | Mew cannot copy Crobat. | Mew copies Crobat. | [18e2f134][game-18e2f134] <!-- test copying::transform::opponent_infiltrator_cannot_copy_a_target_behind_a_substitute --> <!-- observed true, expected false --> |
| Player. Mew already copied Mew. Jolteon enters. | Mew stays in the first form. | Mew copies Jolteon. | [18e2f134][game-18e2f134] <!-- test copying::transform::player_a_transformed_user_cannot_copy_the_replacement --> <!-- observed JOLTEON, expected MEW --> |
| Opponent. Mew already copied Mew. Jolteon enters. | Mew stays in the first form. | Mew copies Jolteon. | [18e2f134][game-18e2f134] <!-- test copying::transform::opponent_a_transformed_user_cannot_copy_the_replacement --> <!-- observed JOLTEON, expected MEW --> |
| Player. Mew has No Guard. Crobat uses Fly. | Mew copies Crobat. | Mew does not transform. | [18e2f134][game-18e2f134] <!-- test copying::transform::player_no_guard_allows_a_copy_during_fly --> <!-- observed false, expected true --> |
| Opponent. Mew has No Guard. Crobat uses Fly. | Mew copies Crobat. | Mew does not transform. | [18e2f134][game-18e2f134] <!-- test copying::transform::opponent_no_guard_allows_a_copy_during_fly --> <!-- observed false, expected true --> |
| Player. Raichu has No Guard and uses Dig. | Ditto copies Raichu. | Ditto does not transform. | [18e2f134][game-18e2f134] <!-- test copying::transform::player_no_guard_allows_a_copy_during_dig --> <!-- observed false, expected true --> |
| Opponent. Raichu has No Guard and uses Dig. | Ditto copies Raichu. | Ditto does not transform. | [18e2f134][game-18e2f134] <!-- test copying::transform::opponent_no_guard_allows_a_copy_during_dig --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew takes Inner Focus. Crobat uses Substitute. | Mew cannot copy Crobat. |
| Crobat has no substitute after Skill Swap. | Mew copies Crobat with either ability. |
| Mew uses Transform for the first time when Jolteon enters. | Mew copies Jolteon. |
| Mew has Guts during Fly. Raichu has Static during Dig. | Each copy fails. |

The [eligibility checks](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/transform.asm#L1-L34) test the target for a previous transformation.
The [hidden target check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L6464-L6468) reads the Fly and Dig flags.
A separate build rejected a second transformation and checked the substitute for all users.
It permitted a hidden target with No Guard on either side.
All 100 checks in the initial comparison passed on that build.

## Attack items after Transform

The [attack item tests](../tests/battles/copying/offense.rs) compare an original holder with Mew after Transform.
Both use the same move against the same defender.
The damage tests use the maximum roll. The critical hit tests use roll 11 of 0 to 23.

The articles for [Light Ball](https://wiki.pokemonwiki.com/wiki/でんきだま), [Thick Club](https://wiki.pokemonwiki.com/wiki/ふといホネ), [Leek](https://wiki.pokemonwiki.com/wiki/ながねぎ) and [Lucky Punch](https://wiki.pokemonwiki.com/wiki/ラッキーパンチ) distinguish two rules.
Generation II and generations V and later use the original species.
Generations III and IV use the copied species.
The reference game uses the second rule for these items.
The tests use the first rule. Confirm the intended generation before a change to the game.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew copies Pikachu. Light Ball and Headbutt. | 22 HP of damage. | 43 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::player_light_ball_does_not_boost_headbutt_for_mew_as_pikachu --> <!-- observed 43, expected 22 --> |
| Opponent. Mew copies Pikachu. Light Ball and Headbutt. | 22 HP of damage. | 43 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::opponent_light_ball_does_not_boost_headbutt_for_mew_as_pikachu --> <!-- observed 43, expected 22 --> |
| Player. Mew copies Pikachu. Light Ball and Swift. | 19 HP of damage. | 37 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::player_light_ball_does_not_boost_swift_for_mew_as_pikachu --> <!-- observed 37, expected 19 --> |
| Opponent. Mew copies Pikachu. Light Ball and Swift. | 19 HP of damage. | 37 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::opponent_light_ball_does_not_boost_swift_for_mew_as_pikachu --> <!-- observed 37, expected 19 --> |
| Player. Mew copies Cubone. Thick Club and Headbutt. | 19 HP of damage. | 37 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::player_thick_club_does_not_boost_headbutt_for_mew_as_cubone --> <!-- observed 37, expected 19 --> |
| Opponent. Mew copies Cubone. Thick Club and Headbutt. | 19 HP of damage. | 37 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::opponent_thick_club_does_not_boost_headbutt_for_mew_as_cubone --> <!-- observed 37, expected 19 --> |
| Player. Mew copies Marowak. Thick Club and Headbutt. | 27 HP of damage. | 53 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::player_thick_club_does_not_boost_headbutt_for_mew_as_marowak --> <!-- observed 53, expected 27 --> |
| Opponent. Mew copies Marowak. Thick Club and Headbutt. | 27 HP of damage. | 53 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::offense::opponent_thick_club_does_not_boost_headbutt_for_mew_as_marowak --> <!-- observed 53, expected 27 --> |
| Player. Mew copies Farfetch’d and holds Leek. | Normal hit. | Critical hit. | [18e2f134][game-18e2f134] <!-- test copying::offense::player_leek_does_not_give_a_critical_hit_for_mew_as_farfetchd --> <!-- observed true, expected false --> |
| Opponent. Mew copies Farfetch’d and holds Leek. | Normal hit. | Critical hit. | [18e2f134][game-18e2f134] <!-- test copying::offense::opponent_leek_does_not_give_a_critical_hit_for_mew_as_farfetchd --> <!-- observed true, expected false --> |
| Player. Mew copies Sirfetch’d and holds Leek. | Normal hit. | Critical hit. | [18e2f134][game-18e2f134] <!-- test copying::offense::player_leek_does_not_give_a_critical_hit_for_mew_as_sirfetchd --> <!-- observed true, expected false --> |
| Opponent. Mew copies Sirfetch’d and holds Leek. | Normal hit. | Critical hit. | [18e2f134][game-18e2f134] <!-- test copying::offense::opponent_leek_does_not_give_a_critical_hit_for_mew_as_sirfetchd --> <!-- observed true, expected false --> |
| Player. Mew copies Chansey and holds Lucky Punch. | Normal hit. | Critical hit. | [18e2f134][game-18e2f134] <!-- test copying::offense::player_lucky_punch_does_not_give_a_critical_hit_for_mew_as_chansey --> <!-- observed true, expected false --> |
| Opponent. Mew copies Chansey and holds Lucky Punch. | Normal hit. | Critical hit. | [18e2f134][game-18e2f134] <!-- test copying::offense::opponent_lucky_punch_does_not_give_a_critical_hit_for_mew_as_chansey --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Pikachu holds Light Ball. | Headbutt does 43 HP of damage. Swift does 37. |
| Cubone or Marowak holds Thick Club. | Headbutt does 37 or 53 HP of damage, respectively. |
| Mew copies Cubone or Marowak and holds Thick Club. | Swift gets no damage increase. |
| Farfetch’d and Sirfetch’d hold Leek. Chansey holds Lucky Punch. | Each gets a critical hit on roll 11. |

The [item check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1341-L1407) reads the current species and form.
It controls the [critical hit bonus](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1220-L1234) and the [attack bonus](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4069-L4095).
A separate build skipped this check for transformed users and gave them no bonus.
All 72 checks for attack, defense and Speed items passed on that build.
This comparison does not establish the rule for a holder that was eligible before Transform.

## Quick Powder on a copy of Ditto

**The sources disagree.**
The [Speed tests](../tests/battles/copying/defense_and_speed.rs) use [スピードパウダー](https://wiki.pokemonwiki.com/wiki/スピードパウダー), revision 612478.
It excludes a holder that copies Ditto.
[Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Transform_(move)#Items) uses the copied species for Quick Powder.
[Game commit b953d25d](https://github.com/Rangi42/polishedcrystal/commit/b953d25d1ee7be67b3933bf97168714c2a81b73f) changed the check to use the active species.
The [current check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L405-L412) uses the same rule as Bulbapedia.
These results need confirmation on a cartridge.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew holds Quick Powder and copies Ditto. | Speed stays at 128. | Speed increases to 256. | [18e2f134][game-18e2f134] <!-- test copying::defense_and_speed::player_quick_powder_does_not_apply_to_mew_as_ditto --> <!-- observed 256, expected 128 --> |
| Opponent. Mew holds Quick Powder and copies Ditto. | Speed stays at 128. | Speed increases to 256. | [18e2f134][game-18e2f134] <!-- test copying::defense_and_speed::opponent_quick_powder_does_not_apply_to_mew_as_ditto --> <!-- observed 256, expected 128 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew holds Quick Powder before it copies Ditto. | Speed does not change. |
| Ditto holds Quick Powder before it copies Mew. | Speed doubles. |
| Ditto holds Quick Powder after it copies Mew. | The bonus ends. |

## Flash Fire after a change of ability

The [tests](../tests/battles/copying/flash_fire.rs) start with Skill Swap.
Mew takes Flash Fire. Ember activates it. Mew then copies a second Flareon with Guts.
The second Flareon switches out. Mew uses Ember against another Mew at the maximum damage roll.

[もらいび](https://wiki.pokemonwiki.com/wiki/もらいび), revision 730491, states that the bonus ends when the user loses Flash Fire.
[Champions entry 495](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A496:I496) reports that the Flash Fire state continues after Transform.
It does not specify whether the user still had Flash Fire or give the damage after a change to Guts.
The test uses the Japanese rule for a change of ability. Confirm the intended rule for this combination.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew copies Guts after it activates Flash Fire. | Ember does 21 HP of damage. | Ember does 30 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::flash_fire::player_ember_loses_the_bonus_after_copying_guts --> <!-- observed 30, expected 21 --> |
| Opponent. Mew copies Guts after it activates Flash Fire. | Ember does 21 HP of damage. | Ember does 30 HP of damage. | [18e2f134][game-18e2f134] <!-- test copying::flash_fire::opponent_ember_loses_the_bonus_after_copying_guts --> <!-- observed 30, expected 21 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew copies Flash Fire after it activates Flash Fire. | Ember does 30 HP of damage. |
| Mew uses Skill Swap but receives Growl in place of Ember. | Ember does 21 HP of damage with either ability. |
| Only the target has an active Flash Fire bonus. | Mew copies the ability without the bonus. |

The [damage check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4330-L4343) reads the Flash Fire flag and the move type.

## Pressure on a move from Metronome

The [Metronome tests](../tests/battles/copying/metronome.rs) start with 4 PP.
[プレッシャー](https://wiki.pokemonwiki.com/wiki/プレッシャー), revision 718665, distinguishes two rules.
In generation III and generations V and later, a move that hits a Pressure target costs an extra PP.
In generation IV, a move such as Metronome that first targets the user has no extra cost.
The test uses the later rule. The reference game gives the generation IV result.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Metronome calls Tackle against Mewtwo with Pressure. | 2 PP remain. | 3 PP remain. | [18e2f134][game-18e2f134] <!-- test copying::metronome::player_called_tackle_spends_an_extra_pp_against_pressure --> <!-- observed 3, expected 2 --> |
| Opponent. Metronome calls Tackle against Mewtwo with Pressure. | 2 PP remain. | 3 PP remain. | [18e2f134][game-18e2f134] <!-- test copying::metronome::opponent_called_tackle_spends_an_extra_pp_against_pressure --> <!-- observed 3, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mewtwo has Insomnia. Metronome calls Tackle. | 3 PP remain. |
| Metronome calls Defense Curl against Pressure or Insomnia. | 3 PP remain. |
| Metronome rejects Struggle and Metronome before it calls Defense Curl. | 3 PP remain in battle and in the party. |

The [move selector](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/metronome.asm#L30-L34) calls [ResetTurn](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L628-L643).
The [PP check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1148-L1157) returns early for a called move.

## Sketch after Metronome

The [Sketch tests](../tests/battles/copying/sketch.rs) check which move Smeargle learns.
Jolteon acts first. Swords Dance increases its Attack by two stages in both cases.
[スケッチ](https://wiki.pokemonwiki.com/wiki/スケッチ), revision 719064, specifies the selected move from generation IV.
[Generation II](https://bulbapedia.bulbagarden.net/wiki/Sketch_(move)#Generation_II) uses the called move.
The reference game gives neither result.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Metronome calls Swords Dance before Sketch. | Smeargle learns Metronome. | Smeargle keeps Sketch. | [18e2f134][game-18e2f134] <!-- test copying::sketch::player_copies_metronome_instead_of_the_called_move --> <!-- observed SKETCH, expected METRONOME --> |
| Opponent. Metronome calls Swords Dance before Sketch. | Smeargle learns Metronome. | Smeargle keeps Sketch. | [18e2f134][game-18e2f134] <!-- test copying::sketch::opponent_copies_metronome_instead_of_the_called_move --> <!-- observed SKETCH, expected METRONOME --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Jolteon selects Swords Dance directly. | Smeargle learns Swords Dance. |
| Jolteon selects Growl with 1 PP. | Smeargle learns Growl with 40 PP. |

[Metronome](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/metronome.asm#L1-L4) [clears the move records](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L6164-L6174).
The [text routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/used_move_text.asm#L22-L40) skips the update for a called move.
[Sketch](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/sketch.asm#L22-L38) reads an empty record.

### Separate build for the copy tests

A separate build started with [game 8d20fd09][game-8d20fd09].
It kept the selected move in the record for Sketch.
It applied Pressure to a called attack and checked the current ability before it applied the Flash Fire bonus.
It also applied the [Transform checks](#transform-and-target-selection) and [item restrictions](#attack-items-after-transform) from the other comparisons.
All 352 [copy tests](mechanics.md#moves-and-abilities-that-copy-a-target) passed on this build.
This result applies only to the conditions in these tests.
It does not determine which generation the game should use.

## Reversal with more than 255 HP

The [tests](../tests/battles/power/reversal.rs) use Squirtle as the target.
[Reversal has no random damage variation](https://github.com/Rangi42/polishedcrystal/commit/c6825f63939afebce2cecfe15c21b8d77f540b1d). The attack is not a critical hit.
[きしかいせい](https://wiki.pokemonwiki.com/wiki/きしかいせい), revision 685835, gives the power for each HP range.
Multiply the current HP by 48. Divide by the maximum HP. Discard the fraction.

The [game calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L4578-L4644) divides both numbers by four if the maximum HP exceeds 255.
It discards part of the maximum HP.
The calculation uses the equivalent of 324 HP for Snorlax and 520 HP for Blissey.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Snorlax has 115 of 325 HP. | Power 80. Damage 54 HP. | Power 40. Damage 28 HP. | [18e2f134][game-18e2f134] <!-- test power::reversal::player_power_80_at_115_of_325_hp --> <!-- observed 28, expected 54 --> |
| Opponent. Snorlax has 115 of 325 HP. | Power 80. Damage 54 HP. | Power 40. Damage 28 HP. | [18e2f134][game-18e2f134] <!-- test power::reversal::opponent_power_80_at_115_of_325_hp --> <!-- observed 28, expected 54 --> |
| Player. Snorlax has 223 of 325 HP. | Power 40. Damage 28 HP. | Power 20. Damage 15 HP. | [18e2f134][game-18e2f134] <!-- test power::reversal::player_power_40_at_223_of_325_hp --> <!-- observed 15, expected 28 --> |
| Opponent. Snorlax has 223 of 325 HP. | Power 40. Damage 28 HP. | Power 20. Damage 15 HP. | [18e2f134][game-18e2f134] <!-- test power::reversal::opponent_power_40_at_223_of_325_hp --> <!-- observed 15, expected 28 --> |
| Player. Blissey has 358 of 522 HP. | Power 40. Damage 9 HP. | Power 20. Damage 5 HP. | [18e2f134][game-18e2f134] <!-- test power::reversal::player_power_40_at_358_of_522_hp --> <!-- observed 5, expected 9 --> |
| Opponent. Blissey has 358 of 522 HP. | Power 40. Damage 9 HP. | Power 20. Damage 5 HP. | [18e2f134][game-18e2f134] <!-- test power::reversal::opponent_power_40_at_358_of_522_hp --> <!-- observed 5, expected 9 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Snorlax has 114 or 116 of 325 HP. | Damage is 54 HP at 114 HP and 28 HP at 116 HP. |
| Snorlax has 222 or 224 of 325 HP. | Damage is 28 HP at 222 HP and 15 HP at 224 HP. |
| Blissey has 357 or 359 of 522 HP. | Damage is 9 HP at 357 HP and 5 HP at 359 HP. |
| Raichu has 97 maximum HP. Snorlax has 316 maximum HP. | Each power change occurs at the specified HP on both sides. |

A separate local build used the full maximum HP in the division.
All 94 Reversal checks passed on that build.

## Hidden Power after Transform

The [tests](../tests/battles/power/hidden_power.rs) give one Mew six even DVs and the other Mew six odd DVs.
The first Mew uses Transform. Then it uses Hidden Power.
[めざめるパワー](https://wiki.pokemonwiki.com/wiki/めざめるパワー), revision 690534, specifies the original values of the user after Transform.
The [game rule](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/hidden_power.asm) permits Fairy in the non-Faithful build.
The routine reads the DVs in the active record.
[Transform](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/transform.asm) puts the DVs of the target in that record.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. The user has even DVs before Transform. | Fighting | Fairy | [18e2f134][game-18e2f134] <!-- test power::hidden_power::player_even_dvs_keep_the_fighting_type_after_transform --> <!-- observed FAIRY, expected FIGHTING --> |
| Opponent. The user has even DVs before Transform. | Fighting | Fairy | [18e2f134][game-18e2f134] <!-- test power::hidden_power::opponent_even_dvs_keep_the_fighting_type_after_transform --> <!-- observed FAIRY, expected FIGHTING --> |
| Player. The user has odd DVs before Transform. | Fairy | Fighting | [18e2f134][game-18e2f134] <!-- test power::hidden_power::player_odd_dvs_keep_the_fairy_type_after_transform --> <!-- observed FIGHTING, expected FAIRY --> |
| Opponent. The user has odd DVs before Transform. | Fairy | Fighting | [18e2f134][game-18e2f134] <!-- test power::hidden_power::opponent_odd_dvs_keep_the_fairy_type_after_transform --> <!-- observed FIGHTING, expected FAIRY --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The user has even DVs and uses Defense Curl first. | Hidden Power has the Fighting type. |
| The user has odd DVs and uses Defense Curl first. | Hidden Power has the Fairy type. |
| The user keeps its own DVs. | All 64 combinations of even and odd DVs give the specified type on each side. |

## Pay Day against a substitute

The [tests](../tests/battles/pay_day/coins.rs) check the coin total immediately after the attack.
The [game change](https://github.com/Rangi42/polishedcrystal/commit/d8e0747cd9a32d09cf0d4f099eeb37ff5ea9054e) prevents coins when the hit goes to a substitute.
[Pay Day](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/move_effects/pay_day.asm#L1-L12) checks for a substitute after damage.
At that time the substitute is gone.
The [hit record](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L1327-L1334) still identifies the recipient of the damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Level 100 Mew breaks the substitute of Jolteon. | ¥0 | ¥500 | [18e2f134][game-18e2f134] <!-- test pay_day::coins::player_breaking_a_substitute_gives_no_coins --> <!-- observed 500, expected 0 --> |
| Opponent. Level 100 Mew breaks the substitute of Jolteon. | ¥0 | ¥500 | [18e2f134][game-18e2f134] <!-- test pay_day::coins::opponent_breaking_a_substitute_gives_no_coins --> <!-- observed 500, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Level 30 Mew hits the substitute. It stays in place. | The coin total is ¥0. |
| Level 30 Crobat has Inner Focus and hits the substitute. | The coin total is ¥0. |
| Level 30 Crobat has Infiltrator and hits Jolteon directly. | The coin total is ¥150. |

## Pay Day after capture and in the Battle Tower

These two [tests](../tests/battles/pay_day/wallet.rs) compare the game with later versions.
They do not establish a defect in Polished Crystal.
[ネコにこばん](https://wiki.pokemonwiki.com/wiki/ネコにこばん), revision 695179, excludes the Battle Tower and a capture from payment.
Generation II permits payment after a capture.
The game sets a [capture flag](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/items/item_effects.asm#L254-L255).
The [payment routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L8194-L8235) checks the low four bits of the result.
The [Battle Tower code](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L2307-L2322) has a separate check for coins.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Use Pay Day. Then catch the target with a Master Ball. | No money added. | The player gets ¥150. | [18e2f134][game-18e2f134] <!-- test pay_day::wallet::a_capture_gives_no_payment --> <!-- observed 150, expected 0 --> |
| Use Pay Day to win in the Battle Tower. | No money added. | The player gets ¥150. | [18e2f134][game-18e2f134] <!-- test pay_day::wallet::the_battle_tower_pays_no_coins_for_pay_day --> <!-- observed 150, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Tackle before a capture or to win in the Battle Tower. | The player gets ¥0. |
| Use Pay Day and then escape, use Roar, lose or give up. | The player gets ¥0. |
| Win a wild battle with Pay Day. | The player gets ¥150. The message shows ¥150. |
| Use an Amulet Coin in the same wild battle. | The player gets ¥300. The message shows ¥300. |
| Win a standard trainer battle with Pay Day. | The player gets the prize and ¥150. |

A separate local build changed the Reversal calculation, the DV source and the Pay Day checks.
All 314 checks in the [power](../tests/battles/power) and [Pay Day](../tests/battles/pay_day) groups passed on that build.
This comparison identifies the effect of the changes. It does not specify the intended game rules.

## Link results after two final knockouts

Each trainer has only one Pokémon. Both Pokémon faint in the same turn.
The console at the start of each row must record a loss. The other console must record a win.
Player supplies the clock. Opponent receives the clock.
The [link battle rules](mechanics.md#link-battles) give the order for each cause.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Raichu uses Explosion. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_explosion_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu uses Explosion. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_explosion_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu uses Destiny Bond. Tackle knocks it out. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_destiny_bond_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu uses Destiny Bond. Tackle knocks it out. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_destiny_bond_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Double-Edge knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_double_edge_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Double-Edge knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_double_edge_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Tackle knocks out Snorlax before Life Orb knocks out Raichu. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_life_orb_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Tackle knocks out Snorlax before Life Orb knocks out Raichu. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_life_orb_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Struggle knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_struggle_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Struggle knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_struggle_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu hits a Rocky Helmet holder with Tackle. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_rocky_helmet_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu hits a Rocky Helmet holder with Tackle. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_rocky_helmet_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu hits Alolan Sandslash with Tackle. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_iron_barbs_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu hits Alolan Sandslash with Tackle. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_iron_barbs_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu knocks out Electrode with Quick Attack. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_aftermath_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu knocks out Electrode with Quick Attack. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_aftermath_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu drains Tentacool with Absorb. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_liquid_ooze_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu drains Tentacool with Absorb. | Loss. | Draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_liquid_ooze_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Explosion message. | Lost against PB! | Tied against PB! | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_explosion_shows_a_loss_for_the_user --> <!-- observed "Tied against PB!", expected "Lost against PB!" --> |
| Opponent. Explosion message. | Lost against PA! | Tied against PA! | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_explosion_shows_a_loss_for_the_user --> <!-- observed "Tied against PA!", expected "Lost against PA!" --> |
| Player. Total score after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_explosion_adds_one_loss_to_the_total --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |
| Opponent. Total score after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_explosion_adds_one_loss_to_the_total --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |
| Player. Record against the other trainer after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::player_explosion_adds_one_loss_against_this_trainer --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |
| Opponent. Record against the other trainer after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [18e2f134][game-18e2f134] <!-- test link::simultaneous::opponent_explosion_adds_one_loss_against_this_trainer --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |

| Control that passed | Expected and actual result |
| --- | --- |
| All nine causes. Both clock roles. | The console of the second trainer to lose the last Pokémon shows a win. |
| Explosion. The other trainer wins. | The message names the trainer who lost. The total and the trainer record each show one win. |
| Explosion. The target survives. | The user loses. |
| Tackle. Only the target faints. | The target loses. The attacker wins. |
| Both trainers forfeit. | Both consoles record a draw. |

[The first check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L777-L842) uses the order of the two knockouts to select the winner.
[The second check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L2701-L2716) runs only on the losing console.
It changes the loss to a draw if the other team has no Pokémon left.
[The result screen](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/core.asm#L8246-L8283) shows and saves that draw.
The Explosion tests check the message, the total and the score for the other trainer separately.

In a separate local build of [8d20fd09][game-8d20fd09], I removed the second check.
All 48 tests in `link::simultaneous` passed on that build.
The reference game has no changes.

## Everstone and the evolution method

Each member holds Everstone before the battle.
The [item description](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/data/items/descriptions.asm#L696-L698) says that the item prevents evolution.
The [tests by method](mechanics.md#everstone) compare the holder with a member that holds a different item.
The tests examine the party when the selected evolution check occurs.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| During battle. Galarian Farfetch'd makes three critical hits. | The holder stays Farfetch'd. | The holder evolves into Sirfetch'd. | [18e2f134][game-18e2f134] <!-- test evolution::critical_hits::everstone_prevents_evolution_during_battle_after_three_critical_hits --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| After battle. Galarian Farfetch'd makes three critical hits. | The holder stays Farfetch'd. | The holder evolves into Sirfetch'd. | [18e2f134][game-18e2f134] <!-- test evolution::critical_hits::everstone_prevents_evolution_after_three_critical_hits --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| During battle. Aipom knows Double Slap. | The holder stays Aipom. | The holder evolves into Ambipom. | [18e2f134][game-18e2f134] <!-- test evolution::everstone::everstone_blocks_known_move_evolution_during_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| After battle. Aipom knows Double Slap. | The holder stays Aipom. | The holder evolves into Ambipom. | [18e2f134][game-18e2f134] <!-- test evolution::everstone::everstone_blocks_known_move_evolution_after_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| During battle. Eevee gains a level in Ice Path. | The holder stays Eevee. | The holder evolves into Glaceon. | [18e2f134][game-18e2f134] <!-- test evolution::everstone::everstone_blocks_location_evolution_during_battle --> <!-- observed GLACEON, expected EEVEE --> |
| After battle. Eevee gains a level in Ice Path. | The holder stays Eevee. | The holder evolves into Glaceon. | [18e2f134][game-18e2f134] <!-- test evolution::everstone::everstone_blocks_location_evolution_after_battle --> <!-- observed GLACEON, expected EEVEE --> |
| During battle. Mantyke has Remoraid in its party. | The holder stays Mantyke. | The holder evolves into Mantine. | [18e2f134][game-18e2f134] <!-- test evolution::everstone::everstone_blocks_party_evolution_during_battle --> <!-- observed MANTINE, expected MANTYKE --> |
| After battle. Mantyke has Remoraid in its party. | The holder stays Mantyke. | The holder evolves into Mantine. | [18e2f134][game-18e2f134] <!-- test evolution::everstone::everstone_blocks_party_evolution_after_battle --> <!-- observed MANTINE, expected MANTYKE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Bulbasaur at level 16, Pichu at 200 friendship points and Tyrogue at level 20. Both settings. | Everstone prevents evolution. Leftovers permits evolution. |
| Aipom, Eevee and Mantyke with Leftovers. Both settings. | The members evolve into Ambipom, Glaceon and Mantine. |
| Galarian Farfetch'd with Leek. After battle. | The holder evolves into Sirfetch'd. It keeps Leek. |
| Galarian Farfetch'd with Everstone. Item check after battle. | The holder keeps Everstone. The species check fails separately. |

The game checks Everstone for [stats and trades](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/pokemon/evolve.asm#L125-L158), [friendship](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/pokemon/evolve.asm#L192-L207) and [level](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/pokemon/evolve.asm#L353-L362).
The [party check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/pokemon/evolve.asm#L243-L280) and the [location, move and critical hit checks](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/pokemon/evolve.asm#L305-L351) go directly to evolution.

## Farfetch'd at zero HP

Galarian Farfetch'd makes three critical hits.
Dragon Rage removes its last 40 HP.
Raichu enters the battle and wins.
The test checks that Farfetch'd still has zero HP before `finish`.
The [critical hit rule](mechanics.md#critical-hits-and-evolution) requires a surviving member at the end of the battle.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Species after victory. | Farfetch'd. | Sirfetch'd. | [18e2f134][game-18e2f134] <!-- test evolution::critical_hits::a_fainted_farfetchd_cannot_evolve_at_zero_hp --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| HP after victory. | 0 HP. | 6 HP. | [18e2f134][game-18e2f134] <!-- test evolution::critical_hits::a_fainted_member_stays_at_zero_hp_after_three_critical_hits --> <!-- observed 6, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Dragon Rage removes 40 of 41 HP. Three critical hits. | The survivor evolves into Sirfetch'd. Its HP increases from 1 to 7. |
| Dragon Rage removes the last 40 HP. Two critical hits. | The fainted member keeps zero HP. |
| Dragon Rage removes 40 of 41 HP. Two critical hits. | The survivor keeps 1 HP. |

The [evolution check](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/pokemon/evolve.asm#L337-L351) reads the critical hit count.
It does not check HP.
The [stat calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/pokemon/evolve.asm#L452-L483) adds the increase in maximum HP to zero.

A separate local build of [8d20fd09][game-8d20fd09] checked Everstone before all four affected methods.
It also required positive HP for the critical hit method.
All 61 tests in `evolution::everstone` and `evolution::critical_hits` passed on this build.
This comparison includes the [eight Everstone checks](#everstone-and-the-evolution-method).

## Three critical hits without a level

Only [Galarian Farfetch'd](https://wiki.pokemonwiki.com/wiki/カモネギ) can use this method in the [test group](../tests/battles/evolution/critical_trigger.rs).
Each of the other eight species must gain a level.
Each test checks the level before and after the end of the battle.
The first column gives the selected evolution option.
The failure occurs at the end of the battle with either option.

The [critical hit routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L2910-L2932) sets the evolution flag after the third hit.
It does not check the species or form.
See the [evolution rules](mechanics.md#evolution-during-and-after-battle) for the other requirements.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| During battle. Bulbasaur. Level 30. | Bulbasaur | Ivysaur | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::bulbasaur_needs_a_level_with_evolution_during_battle --> <!-- observed IVYSAUR, expected BULBASAUR --> |
| After battle. Bulbasaur. Level 30. | Bulbasaur | Ivysaur | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::bulbasaur_needs_a_level_with_evolution_after_battle --> <!-- observed IVYSAUR, expected BULBASAUR --> |
| During battle. Tyrogue. Equal Attack and Defense. | Tyrogue | Hitmontop | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::tyrogue_needs_a_level_with_evolution_during_battle --> <!-- observed HITMONTOP, expected TYROGUE --> |
| After battle. Tyrogue. Equal Attack and Defense. | Tyrogue | Hitmontop | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::tyrogue_needs_a_level_with_evolution_after_battle --> <!-- observed HITMONTOP, expected TYROGUE --> |
| During battle. Pichu. Friendship 200. | Pichu | Pikachu | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::pichu_needs_a_level_with_evolution_during_battle --> <!-- observed PIKACHU, expected PICHU --> |
| After battle. Pichu. Friendship 200. | Pichu | Pikachu | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::pichu_needs_a_level_with_evolution_after_battle --> <!-- observed PIKACHU, expected PICHU --> |
| During battle. Aipom. It knows Double Slap. | Aipom | Ambipom | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::aipom_needs_a_level_with_evolution_during_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| After battle. Aipom. It knows Double Slap. | Aipom | Ambipom | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::aipom_needs_a_level_with_evolution_after_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| During battle. Eevee. In Ice Path. | Eevee | Glaceon | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::eevee_needs_a_level_with_evolution_during_battle --> <!-- observed GLACEON, expected EEVEE --> |
| After battle. Eevee. In Ice Path. | Eevee | Glaceon | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::eevee_needs_a_level_with_evolution_after_battle --> <!-- observed GLACEON, expected EEVEE --> |
| During battle. Mantyke. Remoraid is in the party. | Mantyke | Mantine | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::mantyke_needs_a_level_with_evolution_during_battle --> <!-- observed MANTINE, expected MANTYKE --> |
| After battle. Mantyke. Remoraid is in the party. | Mantyke | Mantine | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::mantyke_needs_a_level_with_evolution_after_battle --> <!-- observed MANTINE, expected MANTYKE --> |
| During battle. Onix. It holds Metal Coat. | Onix | Steelix | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::onix_needs_a_level_with_evolution_during_battle --> <!-- observed STEELIX, expected ONIX --> |
| After battle. Onix. It holds Metal Coat. | Onix | Steelix | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::onix_needs_a_level_with_evolution_after_battle --> <!-- observed STEELIX, expected ONIX --> |
| During battle. Scyther. It holds Hard Stone. | Scyther | Kleavor | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::scyther_needs_a_level_with_evolution_during_battle --> <!-- observed KLEAVOR, expected SCYTHER --> |
| After battle. Scyther. It holds Hard Stone. | Scyther | Kleavor | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::scyther_needs_a_level_with_evolution_after_battle --> <!-- observed KLEAVOR, expected SCYTHER --> |
| During battle. Check the item on Onix. | Metal Coat | No item | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::onix_keeps_the_metal_coat_without_a_level_with_evolution_during_battle --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| After battle. Check the item on Onix. | Metal Coat | No item | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::onix_keeps_the_metal_coat_without_a_level_with_evolution_after_battle --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| During battle. Check the item on Scyther. | Hard Stone | No item | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::scyther_keeps_the_hard_stone_without_a_level_with_evolution_during_battle --> <!-- observed NO_ITEM, expected HARD_STONE --> |
| After battle. Check the item on Scyther. | Hard Stone | No item | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::scyther_keeps_the_hard_stone_without_a_level_with_evolution_after_battle --> <!-- observed NO_ITEM, expected HARD_STONE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The third knockout gives no level and no critical hit. | All eight species stay the same. Both holders keep their items. |
| The third critical hit also gives a level. | All eight species evolve. The game consumes Metal Coat and Hard Stone. |
| Galarian Farfetch'd has three critical hits and HP at victory. | It evolves without a level. A Revive can restore the required HP. |

**Earlier game.** I repeated all 20 checks in this table on [8d20fd09][game-8d20fd09].
Each check gave the same result as on the reference game.

**Comparison build.** On a copy of [18e2f134][game-18e2f134], I set this flag only on the third critical hit by Galarian Farfetch'd.
I also cleared the flag after [cancellation](#a-level-on-the-third-critical-hit).
All 74 checks for these triggers, cancellation, and Revive passed.
The reference game passed 50 of those checks.

## A level on the third critical hit

The [tests](../tests/battles/evolution/critical_trigger.rs) select evolution during battle.
The third critical hit gives one level. The last hit gives no level and is not critical.
The tests check the species before the last hit and after victory.
Each cancellation test also checks the message that confirms the stop.

[Bulbasaur](https://wiki.pokemonwiki.com/wiki/フシギダネ) must become Ivysaur first.
[Ivysaur](https://wiki.pokemonwiki.com/wiki/フシギソウ) needs a new level to evolve again.
For the Polished Crystal option, the tests expect one offer for the same event.
The [cancellation routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/evolve_battle.asm#L88-L95) leaves the [critical hit flag](#three-critical-hits-without-a-level) set.

**Earlier game.** All four checks in this table gave the same results on [8d20fd09][game-8d20fd09].

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Bulbasaur reaches level 32. Accept the first evolution. | Ivysaur | Venusaur | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::a_level_on_the_third_critical_hit_cannot_give_two_evolutions --> <!-- observed VENUSAUR, expected IVYSAUR --> |
| Press B for Galarian Farfetch'd. | Galarian Farfetch'd | Sirfetch'd | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::the_last_turn_without_a_new_critical_hit_respects_the_b_button --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| Press B for Onix. Check the species. | Onix | Steelix | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::a_third_critical_hit_cannot_cancel_the_choice_to_keep_onix --> <!-- observed STEELIX, expected ONIX --> |
| Press B for Onix. Check the item. | Metal Coat | No item | [18e2f134][game-18e2f134] <!-- test evolution::critical_trigger::cancellation_on_the_third_critical_hit_preserves_the_metal_coat --> <!-- observed NO_ITEM, expected METAL_COAT --> |

| Control that passed | Expected and actual result |
| --- | --- |
| An ordinary hit gives the same level. | Bulbasaur evolves once. If the player presses B for Onix, it keeps Metal Coat. |
| Select evolution after battle. Give Bulbasaur the same level. | Ivysaur is in the party after victory with either kind of hit. |
| Accept the evolution of Galarian Farfetch'd. | Sirfetch'd stays in the party. |

## Leech Seed

**The recovery amount differs from the standard games.**
[Game commit f0dc1d1a](https://github.com/Rangi42/polishedcrystal/commit/f0dc1d1a686e40bc4a8c5bfd1b8c3721949c73f0) changed Leech Seed recovery to half the calculated damage in January 2019.
It also specified 65% with Big Root.
The rows below keep the standard values for comparison.
A difference in this amount alone does not show a new fault in Polished Crystal.
The 2019 change does not specify what to do if the target has less HP than the damage.
It also does not explain the HP loss with Magic Guard and Liquid Ooze.

The [standard rule](https://pokemondb.net/move/leech-seed) gives the recipient the HP that the target loses.
The [PolishedDex entry](https://www.polisheddex.app/moves/leechseed) does not specify the amount of recovery.
In both [tests](../tests/battles/moves/leech_seed.rs), Snorlax loses 29 HP.

In the [tests with Tentacool](../tests/battles/health/leech_seed.rs), the maximum loss is 14 HP.
Abra starts at 40 HP unless the row gives a different value.
After a switch, Eevee starts at 30 HP.
The [calculation](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L10204-L10213) uses the HP that the seed removes.
[Big Root](https://bulbapedia.bulbagarden.net/wiki/Big_Root#Effect) increases that amount by 30%.
[Liquid Ooze](https://bulbapedia.bulbagarden.net/wiki/Liquid_Ooze_(Ability)#Effect) changes recovery to damage.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) prevents the damage to Abra.

| Failed check | Expected under the standard rule | Actual | Game commit |
| --- | --- | --- | --- |
| Recovery for Venusaur at 30 HP | Gain 29 HP. End with 59 HP. | Gain 14 HP. End with 44 HP. | [18e2f134][game-18e2f134] <!-- test moves::leech_seed::seed_heals_by_the_amount_lost --> <!-- observed 14, expected 29 --> |
| Recovery for Eevee at 20 HP after a switch | Gain 29 HP. End with 49 HP. | Gain 14 HP. End with 34 HP. | [18e2f134][game-18e2f134] <!-- test moves::leech_seed::seed_heals_the_replacement_by_the_full_amount --> <!-- observed 34, expected 49 --> |
| Player. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_a_healthy_target_supplies_fourteen_hp --> <!-- observed 47, expected 54 --> |
| Player. Big Root. Tentacool loses 14 HP. | Abra ends with 58 HP. | Abra ends with 49 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_big_root_increases_recovery_to_eighteen --> <!-- observed 49, expected 58 --> |
| Player. Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 26 HP. | Abra ends with 33 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_liquid_ooze_removes_fourteen_hp --> <!-- observed 33, expected 26 --> |
| Player. Big Root and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 22 HP. | Abra ends with 31 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_big_root_increases_ooze_damage_to_eighteen --> <!-- observed 31, expected 22 --> |
| Player. Magic Guard and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 40 HP. | Abra ends with 33 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_magic_guard_stops_liquid_ooze --> <!-- observed 33, expected 40 --> |
| Player. Magic Guard. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_magic_guard_allows_seed_recovery --> <!-- observed 47, expected 54 --> |
| Player. Tentacool has 8 HP. | Abra ends with 48 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_recovery_uses_the_last_eight_hp --> <!-- observed 47, expected 48 --> |
| Player. Tentacool has 1 HP. | Abra ends with 41 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_recovery_uses_the_last_hp --> <!-- observed 47, expected 41 --> |
| Player. Liquid Ooze. Tentacool has 1 HP. | Abra ends with 39 HP. | Abra ends with 33 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_ooze_uses_the_last_hp --> <!-- observed 33, expected 39 --> |
| Player. Big Root. Tentacool has 8 HP. | Abra ends with 50 HP. | Abra ends with 49 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_big_root_applies_to_the_last_eight_hp --> <!-- observed 49, expected 50 --> |
| Player. Liquid Ooze. Abra starts at 100 HP. | Abra ends with 86 HP. | Abra ends with 93 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_liquid_ooze_hurts_at_full_hp --> <!-- observed 93, expected 86 --> |
| Player. Eevee enters with Big Root. | Eevee ends with 48 HP. | Eevee ends with 39 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_the_replacement_uses_its_own_big_root --> <!-- observed 39, expected 48 --> |
| Player. Eevee enters without the previous member’s Big Root. | Eevee ends with 44 HP. | Eevee ends with 37 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::player_the_replacement_cannot_use_the_previous_big_root --> <!-- observed 37, expected 44 --> |
| Opponent. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_a_healthy_target_supplies_fourteen_hp --> <!-- observed 47, expected 54 --> |
| Opponent. Big Root. Tentacool loses 14 HP. | Abra ends with 58 HP. | Abra ends with 49 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_big_root_increases_recovery_to_eighteen --> <!-- observed 49, expected 58 --> |
| Opponent. Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 26 HP. | Abra ends with 33 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_liquid_ooze_removes_fourteen_hp --> <!-- observed 33, expected 26 --> |
| Opponent. Big Root and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 22 HP. | Abra ends with 31 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_big_root_increases_ooze_damage_to_eighteen --> <!-- observed 31, expected 22 --> |
| Opponent. Magic Guard and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 40 HP. | Abra ends with 33 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_magic_guard_stops_liquid_ooze --> <!-- observed 33, expected 40 --> |
| Opponent. Magic Guard. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_magic_guard_allows_seed_recovery --> <!-- observed 47, expected 54 --> |
| Opponent. Tentacool has 8 HP. | Abra ends with 48 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_recovery_uses_the_last_eight_hp --> <!-- observed 47, expected 48 --> |
| Opponent. Tentacool has 1 HP. | Abra ends with 41 HP. | Abra ends with 47 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_recovery_uses_the_last_hp --> <!-- observed 47, expected 41 --> |
| Opponent. Liquid Ooze. Tentacool has 1 HP. | Abra ends with 39 HP. | Abra ends with 33 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_ooze_uses_the_last_hp --> <!-- observed 33, expected 39 --> |
| Opponent. Big Root. Tentacool has 8 HP. | Abra ends with 50 HP. | Abra ends with 49 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_big_root_applies_to_the_last_eight_hp --> <!-- observed 49, expected 50 --> |
| Opponent. Liquid Ooze. Abra starts at 100 HP. | Abra ends with 86 HP. | Abra ends with 93 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_liquid_ooze_hurts_at_full_hp --> <!-- observed 93, expected 86 --> |
| Opponent. Eevee enters with Big Root. | Eevee ends with 48 HP. | Eevee ends with 39 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_the_replacement_uses_its_own_big_root --> <!-- observed 39, expected 48 --> |
| Opponent. Eevee enters without the previous member’s Big Root. | Eevee ends with 44 HP. | Eevee ends with 37 HP. | [18e2f134][game-18e2f134] <!-- test health::leech_seed::opponent_the_replacement_cannot_use_the_previous_big_root --> <!-- observed 37, expected 44 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| HP loss from a hit on Snorlax at 235 HP | Snorlax loses 29 HP. |
| HP loss and recovery after a miss | Snorlax loses 0 HP. The recipient gains 0 HP. |
| Abra starts at 98 HP. Tentacool loses 14 HP. | Abra stops at 100 HP. |
| Abra starts at 1 HP. Tentacool has Liquid Ooze. | Abra faints. |
| The target has Magic Guard. | The seed stays on the target. Both members keep their HP. |
| The target uses Protect, uses Substitute, or has the Grass type. | The move fails. The seed removes no HP. |

**Diagnostic data.** The [game routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L537) uses the HP absorption calculation.

The [end of turn routine](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/endturn.asm#L532-L554) starts with 1/8 of maximum HP.
It uses the [move calculation](https://github.com/Rangi42/polishedcrystal/blob/18e2f134134f5fa2702c53451e94231fd1ee0b64/engine/battle/effect_commands.asm#L5145-L5149) to divide this amount by two.
A comparison build used the actual HP loss without this division.
It also checked Magic Guard before damage from Liquid Ooze.
All 40 tests with Tentacool or a protected target passed in that build.
All 17 original Leech Seed tests also passed.

## Held items after evolution

[Issue 1784](https://github.com/Rangi42/polishedcrystal/issues/1784) concerns item consumption.
**The species changes correctly in these tests.**
The failed checks apply to the item.

### Eight failures in the item records

The [Seadra tests](../tests/battles/evolution.rs) and [Onix tests](../tests/battles/evolution/consumption.rs) check three records.
The active record has the item for the current battle.
The party record has the item for a team slot.
The backup can restore the item after victory.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Kingdra, active record immediately after evolution during battle | No item | Dragon Scale | [18e2f134][game-18e2f134] <!-- test evolution::during_battle_consumes_the_dragon_scale --> <!-- observed DRAGON_SCALE, expected NO_ITEM --> |
| Kingdra, party record after victory with evolution during battle | No item | Dragon Scale | [18e2f134][game-18e2f134] <!-- test evolution::during_battle_does_not_restore_the_dragon_scale_on_exit --> <!-- observed DRAGON_SCALE, expected NO_ITEM --> |
| Steelix, active record immediately after evolution during battle | No item | Metal Coat | [18e2f134][game-18e2f134] <!-- test evolution::consumption::active_steelix_loses_the_metal_coat_during_battle --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Steelix, backup immediately after evolution during battle | No item (0) | Metal Coat (129) | [18e2f134][game-18e2f134] <!-- test evolution::consumption::evolution_clears_the_matching_item_backup --> <!-- observed 129, expected 0 --> |
| Steelix, active record for evolution after battle | No item (0) | Metal Coat (129) | [18e2f134][game-18e2f134] <!-- test evolution::consumption::after_battle_clears_the_active_item_record --> <!-- observed 129, expected 0 --> |
| Steelix, backup for evolution after battle | No item (0) | Metal Coat (129) | [18e2f134][game-18e2f134] <!-- test evolution::consumption::after_battle_clears_the_matching_item_backup --> <!-- observed 129, expected 0 --> |
| Steelix, original party slot after evolution on the bench and victory | No item | Metal Coat | [18e2f134][game-18e2f134] <!-- test evolution::consumption::bench_evolution_consumes_only_the_item_in_the_original_slot --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Steelix, active record after Trick supplies the Metal Coat | No item | Metal Coat | [18e2f134][game-18e2f134] <!-- test evolution::consumption::evolution_consumes_the_active_item_from_trick --> <!-- observed METAL_COAT, expected NO_ITEM --> |

### Sixteen failures in the party after victory

In the [held item tests](../tests/battles/evolution/held.rs), each member evolves during battle.
Each check reads the party slot after victory.

| Failed check | Expected item after victory | Actual item after victory | Game commit |
| --- | --- | --- | --- |
| Poliwhirl to Politoed | No item | King's Rock | [18e2f134][game-18e2f134] <!-- test evolution::held::poliwhirl::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Slowpoke to Slowking | No item | King's Rock | [18e2f134][game-18e2f134] <!-- test evolution::held::slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Galarian Slowpoke to Galarian Slowking | No item | King's Rock | [18e2f134][game-18e2f134] <!-- test evolution::held::galarian_slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Onix to Steelix | No item | Metal Coat | [18e2f134][game-18e2f134] <!-- test evolution::held::onix::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Koffing to Galarian Weezing | No item | Charcoal | [18e2f134][game-18e2f134] <!-- test evolution::held::koffing::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed CHARCOAL, expected NO_ITEM --> |
| Rhydon to Rhyperior | No item | Protector | [18e2f134][game-18e2f134] <!-- test evolution::held::rhydon::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed PROTECTOR, expected NO_ITEM --> |
| Scyther to Scizor | No item | Metal Coat | [18e2f134][game-18e2f134] <!-- test evolution::held::scyther_metal_coat::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Scyther to Kleavor | No item | Hard Stone | [18e2f134][game-18e2f134] <!-- test evolution::held::scyther_hard_stone::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed HARD_STONE, expected NO_ITEM --> |
| Electabuzz to Electivire | No item | Electirizer | [18e2f134][game-18e2f134] <!-- test evolution::held::electabuzz::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed ELECTIRIZER, expected NO_ITEM --> |
| Magmar to Magmortar | No item | Magmarizer | [18e2f134][game-18e2f134] <!-- test evolution::held::magmar::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed MAGMARIZER, expected NO_ITEM --> |
| Porygon to Porygon2 | No item | Up-Grade | [18e2f134][game-18e2f134] <!-- test evolution::held::porygon::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed UPGRADE, expected NO_ITEM --> |
| Porygon2 to Porygon-Z | No item | Dubious Disc | [18e2f134][game-18e2f134] <!-- test evolution::held::porygon2::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed DUBIOUS_DISC, expected NO_ITEM --> |
| Gligar to Gliscor | No item | Razor Fang | [18e2f134][game-18e2f134] <!-- test evolution::held::gligar::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_FANG, expected NO_ITEM --> |
| Sneasel to Weavile | No item | Razor Claw | [18e2f134][game-18e2f134] <!-- test evolution::held::sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_CLAW, expected NO_ITEM --> |
| Hisuian Sneasel to Sneasler | No item | Razor Claw | [18e2f134][game-18e2f134] <!-- test evolution::held::hisuian_sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_CLAW, expected NO_ITEM --> |
| Happiny to Chansey | No item | Oval Stone | [18e2f134][game-18e2f134] <!-- test evolution::held::happiny::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed OVAL_STONE, expected NO_ITEM --> |

### Controls that passed on the reference game

| Control that passed | Expected and actual result |
| --- | --- |
| Kingdra, party record immediately after evolution during battle | No item |
| Kingdra, party record when evolution occurs after battle | No item |
| The 16 members above, party record when evolution occurs after battle | No item |
| Eevee stays active while Onix evolves on the bench. | Eevee keeps its own Metal Coat. |
| Bulbasaur evolves with Leftovers. | Ivysaur keeps Leftovers. |

**Other builds.** [PR 1785](https://github.com/Rangi42/polishedcrystal/pull/1785) passed all 24 item checks at [84b7076c](https://github.com/Rangi42/polishedcrystal/commit/84b7076c6ef7898f326efc40a53e0888aa170e38).
I also used a copy of [18e2f134][game-18e2f134] with only `engine/pokemon/evolve.asm` from that PR.
All 24 item checks passed on this copy.
Both builds passed all 502 ordinary evolution tests.
The other 34 separate evolution tests failed on both builds.
Their results matched the reference game.
Refer to the [procedure for the PR build](mechanics.md#check-the-proposed-correction).

## Check a difference

1. Start the control tests with `cargo battle`.
2. Use `cargo regressions` to start all the separate tests.
3. To select one group, use a filter. For example, use `cargo regressions abilities::magic_bounce::`.
4. To include the controls, use `cargo battle abilities::magic_bounce:: -- --include-ignored`.
5. Open the [failure files](../README.md#examine-a-failure).
6. Compare the test output with the applicable table.
7. For a new game commit, repeat each check and its controls.
8. If a check fails again, record the new result and the new game commit in that row.
9. Change a commit link only after a new test of that revision.
10. If the reference game has the correction, remove the `ignore` attribute and the failure row.

A failure gives `cargo regressions` a nonzero exit code.
The [GitHub job](../.github/workflows/test.yml) reports these results in its summary.
Each row contains the test name and the observed values in HTML comments.
The job verifies the name and the result for every row.
It also checks the total and the number of failures in each group.
Use `cargo coverage --regressions .local/regressions.log` to repeat the comparison with the saved log.
Check the setup of each new pass before you remove its row.
A new failure, a new pass, or a change in the failure message or values stops the job.
A build error, an incomplete run, or a failure in the usual group also stops the job.

[game-18e2f134]: https://github.com/Rangi42/polishedcrystal/commit/18e2f134134f5fa2702c53451e94231fd1ee0b64
[game-8d20fd09]: https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194
