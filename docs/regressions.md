# Separate regression tests

**692 checks failed on [reference game 1df8af2c](https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0).**

The standard game passed 12,420 of 13,112 checks. The tables below give the 692 failures in 83 groups.
The [Trade Center summary tests](#trade-summaries-with-unequal-party-sizes) account for six of these failures.

**Link tests on [cc0884a9][game-cc0884a9].** Versions 0.1.0 and 1.0.0 of `vibe-emu-core` gave the same results.
Of the 58 link battle failures on [1df8af2c][game-1df8af2c], 34 passed on the later build.
The other 24 gave a [draw when the trainer lost](#link-results-after-two-final-knockouts).
In total, 210 of 234 link battle tests, all 28 Cable Club tests, and 114 of 120 trade tests passed on [cc0884a9][game-cc0884a9].
The two runs gave the same 60 console reports, including 701 screenshots.
The tables below use the reference build for each failure row.

The [previous report](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md) had 761 failed checks on [18e2f134][game-18e2f134].
Of these checks, 273 now pass with the same expected result.
The [Lure Ball test](mechanics.md#lure-ball-in-each-build) now expects five times the initial catch rate when the player fishes in the standard game.
The multiplier of four applies to Faithful.
The other 487 checks still fail. The ordinary run includes the 274 checks that now pass.

Of the previous ordinary tests, 129 now fail.
The first 160 new tests gave 90 passes and 70 failures.
The 152 additional link tests gave 146 passes and six failures.
The two new checks for [poison through a substitute](#synchronize-through-a-substitute) on roll 2 also failed on [18e2f134][game-18e2f134].
The other 68 failures in the first 160 tests passed on that version.

Several failed checks can have the same cause. For example, the [switch routine](#a-switch-changes-the-other-side) changes an ability on the other side.
This also affects [weather and Speed](#weather-and-speed-after-a-switch) and [link battles](#ability-records-on-the-two-consoles).

Each **Cause** gives the operation that explains the result.
For 73 groups, a **Possible correction** gives a change to test.
For 10 groups, a **Rule to confirm** identifies a design decision. A difference alone does not establish a defect.
A **Local check** gives the result for a separate copy of the specified game.
Some copies include changes for more than one group. Each count applies only to the specified tests.
The failure tables give results for the unmodified reference game.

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
| [Magic Bounce](#magic-bounce) | 3 | The game uses all PP, shows the wrong move, and does not apply Growl to the attacker. |
| [Cud Chew](#cud-chew) | 10 | The second use of an Oran Berry restores too many HP. |
| [Pain Split](#pain-split) | 9 | The HP transfer occurs through Protect and a substitute. |
| [Recoil when the substitute breaks](#recoil-when-the-substitute-breaks) | 6 | Brave Bird, Double-Edge, and Flare Blitz cost one quarter of the damage in place of one third. |
| [Skill Swap](#skill-swap) | 2 | Both abilities change after the target uses Protect. |
| [Sleep Talk](#sleep-talk) | 18 | With empty slots, Sleep Talk can call the wrong move or repeat until timeout. |
| [Level Ball](#level-ball) | 4 | The rate doubles again for some targets at level 64 or above. |
| [Trainer switch choices](#trainer-switch-choices) | 3 | The trainer selects a weak reserve or misses a switch to a better reserve. |
| [Maximum HP in the catch rate](#maximum-hp-in-the-catch-rate) | 3 | An odd maximum above 255 can increase the rate. A fourth shake succeeds when it must fail. |
| [Choice items and the selected move](#choice-items-and-the-selected-move) | 53 | Choice Band selects slot 1. Choice Scarf selects slot 3. Choice Specs selects slot 4. |
| [Gorilla Tactics and move selection](#gorilla-tactics-and-move-selection) | 22 | The user can select a different move after the first attack. |
| [Choice items after Imposter](#choice-items-after-imposter) | 6 | Ditto can select Splash after it uses the copied Tackle. |
| [Toxic Spikes and grounded members](#toxic-spikes-and-grounded-members) | 27 | Poison types leave the layers. Other grounded types remove them and avoid poison. |
| [Synchronize and Toxic Spikes](#synchronize-and-toxic-spikes) | 8 | Abra stays healthy. This prevents a check of Synchronize after entry. |
| [Sunlight and move accuracy](#sunlight-and-move-accuracy) | 8 | In sunlight, Thunder and Hurricane use a base accuracy of 70 instead of 50. |
| [Parental Bond after a substitute breaks](#parental-bond-after-a-substitute-breaks) | 8 | The second strike removes only 1 HP with Seismic Toss, Night Shade, or Super Fang. |
| [Parental Bond and an intact substitute](#parental-bond-and-an-intact-substitute) | 3 | The first strike leaves HP in the substitute. The game omits the second strike. |
| [Berserk after the last hit](#berserk-after-the-last-hit) | 3 | Berserk activates after a Berry restores HP above half on the last hit. |
| [Effects after substitute damage](#effects-after-substitute-damage) | 4 | Three effects activate when a substitute breaks. An intact substitute protects an Air Balloon. |
| [Pressure and the entire field](#pressure-and-the-entire-field) | 7 | Seven moves that affect the entire field cost 1 PP each against Pressure. |
| [A switch changes the other side](#a-switch-changes-the-other-side) | 6 | Koffing loses Levitate. Flareon loses its Flash Fire bonus. |
| [Baton Pass and the transferred effects](#baton-pass-and-the-transferred-effects) | 7 | The reserve loses confusion, Focus Energy, or the substitute. |
| [Abilities after a replacement](#abilities-after-a-replacement) | 5 | The player loses Drizzle, Drought, Intimidate, or Bad Dreams. |
| [Weather and Speed after a switch](#weather-and-speed-after-a-switch) | 8 | The player loses the Speed increase when Golduck enters with Damp or leaves with Cloud Nine. |
| [Ability and bonus before Transform](#ability-and-bonus-before-transform) | 4 | Mew loses No Guard, Guts, or an active Flash Fire bonus when the target changes. |
| [Eject Button after a switch move](#eject-button-after-a-switch-move) | 12 | The attacker switches and the holder keeps the Eject Button. |
| [Red Card after a switch move](#red-card-after-a-switch-move) | 8 | A voluntary switch replaces the forced switch. Snorlax keeps the Red Card. |
| [Suction Cups and the Eject Button](#suction-cups-and-the-eject-button) | 2 | The ability of the attacker prevents the holder from leaving. |
| [Red Card before recoil and recovery](#red-card-before-recoil-and-recovery) | 4 | The attacker loses or recovers HP before the forced switch. |
| [Eject Pack after an Attack boost](#eject-pack-after-an-attack-boost) | 4 | The pack stays inactive when the lower stage is zero or positive. |
| [Solar Beam in adverse weather](#solar-beam-in-adverse-weather) | 12 | Solar Beam does full damage in rain, sand, and hail. |
| [Survival after confusion damage](#survival-after-confusion-damage) | 8 | Confusion damage bypasses Sturdy, Focus Sash, and Focus Band. |
| [Synchronize and the random check](#synchronize-and-the-random-check) | 27 | The other member stays healthy after it gives Abra a status. |
| [Synchronize before the Lum Berry message](#synchronize-before-the-lum-berry-message) | 2 | The Synchronize message is missing. Machop keeps its Cheri Berry. |
| [Flinching and the target item](#flinching-and-the-target-item) | 16 | Shell Bell prevents a flinch. Eviolite permits a flinch at the first roll that must fail. |
| [Synchronize through a substitute](#synchronize-through-a-substitute) | 7 | Machop stays healthy in five checks with the usual sequence and in two poison checks on roll 2. |
| [Crash damage with Magic Guard](#crash-damage-with-magic-guard) | 6 | A failed Hi Jump Kick removes half the HP of a user with Magic Guard. |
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
| [Item loss through a substitute](#item-loss-through-a-substitute) | 4 | Thief and Knock Off remove an item when the substitute breaks. |
| [Armor Suit on ordinary Mewtwo](#armor-suit-on-ordinary-mewtwo) | 10 | Ordinary Mewtwo can get Armor Suit and keep its original form. |
| [Berry use after Trick](#berry-use-after-trick) | 16 | The recipient can lose its turn or faint before it uses the Berry. |
| [Berry use during Thief](#berry-use-during-thief) | 6 | The target can eat the Berry before theft. A stolen Berry can activate too late. |
| [Honey Gather at the level limits](#honey-gather-at-the-level-limits) | 11 | The chance increases too late. It never reaches 50%. |
| [Counter and Mirror Coat](#counter-and-mirror-coat) | 16 | Both moves return damage that only the substitute took. |
| [Contrary at the upper Defense limit](#contrary-at-the-upper-defense-limit) | 4 | Contrary uses the Berry and lowers the stat from +6 to +5. The item must stay with the holder. |
| [Gyro Ball power](#gyro-ball-power) | 2 | The game omits one point of power before it applies the limit of 150. |
| [Affection and survival priority](#affection-and-survival-priority) | 3 | Affection takes effect before Sturdy, Focus Sash and Focus Band. |
| [Moxie after Future Sight](#moxie-after-future-sight) | 2 | The original attacker gains one Attack stage. The cartridge reports differ by game. |
| [Life Orb damage at the maximum roll](#life-orb-damage-at-the-maximum-roll) | 4 | Both moves take 24 HP. The standard calculation gives 25 HP. |
| [Magic Bounce and Spikes](#magic-bounce-and-spikes) | 4 | The ability message appears three times. Neither team gets a layer of Spikes. |
| [A second Leech Seed message](#a-second-leech-seed-message) | 2 | The game reports evasion when the target already has a seed. |
| [Transform and target selection](#transform-and-target-selection) | 4 | Transform can copy a target behind a substitute. A second copy succeeds. |
| [Attack items after Transform](#attack-items-after-transform) | 14 | Mew gets the attack or critical hit bonus of the species that it copies. |
| [Quick Powder on a copy of Ditto](#quick-powder-on-a-copy-of-ditto) | 2 | Quick Powder doubles the Speed of Mew after it copies Ditto. The sources disagree. |
| [Flash Fire after a change of ability](#flash-fire-after-a-change-of-ability) | 1 | Ember keeps the Flash Fire bonus when the player copies Guts. |
| [Pressure on a move from Metronome](#pressure-on-a-move-from-metronome) | 2 | Metronome costs 1 PP when it calls Tackle against Pressure. |
| [Sketch after Metronome](#sketch-after-metronome) | 2 | Smeargle keeps Sketch when Metronome calls Swords Dance. |
| [Reversal with more than 255 HP](#reversal-with-more-than-255-hp) | 6 | Reversal changes to a lower power one HP too early at three limits. |
| [Hidden Power after Transform](#hidden-power-after-transform) | 4 | Hidden Power uses the DVs of the target after Transform. |
| [Pay Day against a substitute](#pay-day-against-a-substitute) | 2 | Pay Day adds coins if the hit breaks the substitute. |
| [Pay Day after capture and in the Battle Tower](#pay-day-after-capture-and-in-the-battle-tower) | 2 | The game pays ¥150 in each case. These comparisons depend on the game rules. |
| [Levitate at the start of a link battle](#levitate-at-the-start-of-a-link-battle) | 2 | One console gives Koffing Suction Cups. Earthquake then removes 24 HP on only that console. |
| [Ability records on the two consoles](#ability-records-on-the-two-consoles) | 29 | One console has the wrong ability for the same member. |
| [Link knockouts with damage from an ability](#link-knockouts-with-damage-from-an-ability) | 6 | Raichu survives on the player console. Six checks stop before the outcome. |
| [Link results after two final knockouts](#link-results-after-two-final-knockouts) | 21 | The losing console records a draw. The other console records a win. |
| [Trade summaries with unequal party sizes](#trade-summaries-with-unequal-party-sizes) | 6 | The game checks the local party count for the other party. It can show the wrong member or stop with error 002 or 008. |
| [Everstone and the evolution method](#everstone-and-the-evolution-method) | 8 | The holder evolves after three critical hits, a move check, a location check or a party check. |
| [Farfetch'd at zero HP](#farfetchd-at-zero-hp) | 2 | A fainted Farfetch'd evolves into Sirfetch'd and gains 6 HP. |
| [Three critical hits without a level](#three-critical-hits-without-a-level) | 20 | Eight species evolve at level 30. Two also lose a held item. |
| [A level on the third critical hit](#a-level-on-the-third-critical-hit) | 4 | One level can give two evolutions or a second offer after the player presses B. |
| [Leech Seed](#leech-seed) | 28 | The game uses half the calculated damage. Check the separate limits for low HP and Magic Guard. |
| [Held items after evolution](#held-items-after-evolution) | 24 | The active record or the backup keeps the item. Some items return after victory. |

## Magic Bounce

**Cause.** The [reflection routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/magic_bounce.asm#L57-L82) calls [ResetTurn](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L628-L643). This routine [selects the script](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L195-L204) for Growl. The game restores the previous move and trainer before the [command loop](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L124-L151) runs that script. Eevee uses another PP on each repeat.

**Possible correction.** Save the current script position. Run the reflected script once with the reflection flag set. Restore the saved position and end the original move before restoring the trainer.

**Local check.** On a copy of [b5bea1b3][game-b5bea1b3], this change passed all 35 Magic Bounce checks. These include the three [Growl](#magic-bounce) failures and the four [Spikes](#magic-bounce-and-spikes) failures.

In the [tests for issue 1763](../tests/battles/abilities/magic_bounce.rs), Espeon uses Splash first.
Eevee then uses Growl with 3 PP.
[Magic Bounce](https://www.polisheddex.app/abilities/magicbounce) must reflect Growl once.
Refer to [issue 1763](https://github.com/Rangi42/polishedcrystal/issues/1763).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| PP for Growl after the turn | 2 PP remain. | 0 PP remain. | [1df8af2c][game-1df8af2c] <!-- test abilities::magic_bounce::reflected_move_costs_one_pp --> <!-- observed 0, expected 2 --> |
| Attack change for Eevee | −1 stage | 0 stages | [1df8af2c][game-1df8af2c] <!-- test abilities::magic_bounce::reflects_growl --> <!-- observed 0, expected -1 --> |
| Message `Foe Eevee used Splash!` | 0 occurrences | 3 occurrences | [1df8af2c][game-1df8af2c] <!-- test abilities::magic_bounce::reflection_does_not_announce_the_targets_move_for_the_foe --> <!-- observed unexpected text "Foe Eevee used Splash!" in [ --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Espeon has Magic Bounce. | The Attack of Espeon does not decrease. |
| Espeon has Synchronize. | Growl costs 1 PP. Only the Attack of Espeon decreases. |
| Eevee uses Tackle against Magic Bounce. | Espeon loses HP. |

## Cud Chew

**Cause.** The [second recovery](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3652-L3667) loads the effect code. It leaves the previous value in register C. The [healing routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3719-L3740) uses C as the HP amount.

**Possible correction.** Load the [Oran Berry value](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L144-L145) of 10 HP into C before the second recovery.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the second use called the [held item routine](https://github.com/Rangi42/polishedcrystal/blob/b9f0bc5b9887bc0ff56714a2def9d98f096650fa/engine/battle/effect_commands.asm#L6596-L6613) to get the effect and the amount. All 114 tests in the three Berry groups passed. These include all 10 Oran Berry failures.

[Cud Chew](https://pokemondb.net/ability/cud-chew) must repeat the berry effect at the end of the next turn.
In the [tests](../tests/battles/abilities/cud_chew.rs), Dragon Rage causes the first use of the berry.
The [second group](../tests/battles/berries/cud_chew.rs) starts Farigiraf at 137 HP with an Oran Berry.
The first hit and the first recovery leave 107 HP.
A second hit removes 40 HP in some tests.

The [Bug Bite tests](../tests/battles/berries/repeat_effects.rs) give the attacker an Oran Berry from the target.
If the attacker uses two Berries on turn 1, [Cud Chew](https://bulbapedia.bulbagarden.net/wiki/Cud_Chew_(Ability)#Effect) must repeat only the last effect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Second Oran Berry at 80 HP | Gain 10 HP. End with 90 HP. | Gain 80 HP. End with 160 HP. | [1df8af2c][game-1df8af2c] <!-- test abilities::cud_chew::restores_ten_more_hp_on_the_next_turn --> <!-- observed 160, expected 90 --> |
| Second Oran Berry at 50 HP | Gain 10 HP. End with 60 HP. | Gain 50 HP. End with 100 HP. | [1df8af2c][game-1df8af2c] <!-- test abilities::cud_chew::the_second_oran_heal_is_independent_of_hp --> <!-- observed 100, expected 60 --> |
| Player. Farigiraf has 107 HP on turn 2. | Farigiraf gains 10 HP and finishes with 117 HP. | Farigiraf has 195 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::cud_chew::player_oran_repeats_once_above_half --> <!-- observed 195, expected 117 --> |
| Player. Farigiraf has 67 HP on turn 2. | Farigiraf gains 10 HP and finishes with 77 HP. | Farigiraf has 134 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::cud_chew::player_oran_repeats_once_after_more_damage --> <!-- observed 134, expected 77 --> |
| Opponent. Farigiraf has 107 HP on turn 2. | Farigiraf gains 10 HP and finishes with 117 HP. | Farigiraf has 195 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::cud_chew::opponent_oran_repeats_once_above_half --> <!-- observed 195, expected 117 --> |
| Opponent. Farigiraf has 67 HP on turn 2. | Farigiraf gains 10 HP and finishes with 77 HP. | Farigiraf has 134 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::cud_chew::opponent_oran_repeats_once_after_more_damage --> <!-- observed 134, expected 77 --> |
| Player. Bug Bite takes an Oran Berry. Farigiraf has 60 HP. | The next use of Oran gives 70 HP in total. | Farigiraf has 120 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::repeat_effects::player_repeats_a_stolen_oran --> <!-- observed 120, expected 70 --> |
| Player. Farigiraf uses Sitrus first and Oran second. It has 118 HP. | The next use of Oran gives 128 HP in total. | Farigiraf has 195 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::repeat_effects::player_the_second_berry_is_oran --> <!-- observed 195, expected 128 --> |
| Opponent. Bug Bite takes an Oran Berry. Farigiraf has 60 HP. | The next use of Oran gives 70 HP in total. | Farigiraf has 120 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::repeat_effects::opponent_repeats_a_stolen_oran --> <!-- observed 120, expected 70 --> |
| Opponent. Farigiraf uses Sitrus first and Oran second. It has 118 HP. | The next use of Oran gives 128 HP in total. | Farigiraf has 195 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::repeat_effects::opponent_the_second_berry_is_oran --> <!-- observed 195, expected 128 --> |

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

## Pain Split

**Cause.** The [move sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1445-L1453) checks for a hit. The [HP routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/pain_split.asm#L1-L12) checks only for a hidden target before it changes HP. It ignores Protect and Substitute.

**Possible correction.** Stop before the transfer if the move failed or a substitute blocks it. Keep the check for Fly and Dig.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the transfer routine checked `wAttackMissed` and `CheckSubstituteOpp` before it changed HP. All 74 Pain Split tests passed. Infiltrator still bypassed a substitute. Protect still stopped the move.

The [tests](../tests/battles/moves/pain_split.rs) use the [standard rule for Pain Split](https://bulbapedia.bulbagarden.net/wiki/Pain_Split_(move)).
Protect and a substitute must prevent the HP transfer.
Each pair of values gives the player HP first and the opponent HP second.
The [Crobat tests](../tests/battles/health/pain_split.rs) use 140 HP for Crobat and 83 HP for Mew.
Substitute decreases the HP of Mew to 40 before Pain Split.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Squirtle uses Protect against Gastly. | 40 HP and 100 HP | 70 HP and 70 HP | [1df8af2c][game-1df8af2c] <!-- test moves::pain_split::protect_prevents_the_hp_transfer --> <!-- observed (70, 70), expected (40, 100) --> |
| Gastly uses Pain Split against the player with Protect. | 100 HP and 40 HP | 70 HP and 70 HP | [1df8af2c][game-1df8af2c] <!-- test moves::pain_split::protect_prevents_the_transfer_to_the_opponent --> <!-- observed (70, 70), expected (100, 40) --> |
| Squirtle has a substitute before Pain Split. | 40 HP and 90 HP | 65 HP and 65 HP | [1df8af2c][game-1df8af2c] <!-- test moves::pain_split::a_substitute_prevents_the_hp_transfer --> <!-- observed (65, 65), expected (40, 90) --> |
| Player. Crobat has Inner Focus. Mew uses a substitute. | Crobat has 140 HP. Mew has 40 HP. | Each Pokémon has 90 HP. | [1df8af2c][game-1df8af2c] <!-- test health::pain_split::player_inner_focus_cannot_bypass_a_substitute --> <!-- observed (90, 90), expected (140, 40) --> |
| Player. Crobat has Infiltrator. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [1df8af2c][game-1df8af2c] <!-- test health::pain_split::player_infiltrator_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Player. Crobat has Inner Focus. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [1df8af2c][game-1df8af2c] <!-- test health::pain_split::player_inner_focus_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Opponent. Crobat has Inner Focus. Mew uses a substitute. | Crobat has 140 HP. Mew has 40 HP. | Each Pokémon has 90 HP. | [1df8af2c][game-1df8af2c] <!-- test health::pain_split::opponent_inner_focus_cannot_bypass_a_substitute --> <!-- observed (90, 90), expected (140, 40) --> |
| Opponent. Crobat has Infiltrator. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [1df8af2c][game-1df8af2c] <!-- test health::pain_split::opponent_infiltrator_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Opponent. Crobat has Inner Focus. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [1df8af2c][game-1df8af2c] <!-- test health::pain_split::opponent_inner_focus_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Neither side uses Protect. | 40 HP and 100 HP become 70 HP and 70 HP on either side. |
| Gastly is underground. | 40 HP and 100 HP stay the same. |
| Squirtle uses Protect against Tackle. | Squirtle loses 0 HP. |
| Crobat has Infiltrator. Mew has a substitute. | Each Pokémon has 90 HP. |
| Crobat has Inner Focus. Mew uses Splash. | Each Pokémon has 111 HP. |

**Diagnostic data.** The game shows `Foe Squirtle protected itself!` before `The battlers shared pain!`.

## Recoil when the substitute breaks

**Cause.** The [substitute routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4826-L4835) clears the move effect when the substitute breaks. The [recoil routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5988-L6005) then misses both effects for one third. It divides the damage by four.

**Possible correction.** Use the move identity that remains after the hit. Check Brave Bird, Double-Edge, and Flare Blitz before the calculation for one quarter. Keep the existing checks for Rock Head, Magic Guard, and Struggle.

**Local check.** In a copy of [b5bea1b3][game-b5bea1b3], the routine read `BATTLE_VARS_MOVE_ANIM` for these three moves. All six checks passed. The [Level Ball](#level-ball) and recoil comparison passed all 231 checks.

The [tests](../tests/battles/health/substitute.rs) start with 24 HP for Mew and a substitute with 28 HP for Tentacool.
Each attack removes 28 HP from the substitute. Tentacool loses no HP.
The [rules for recoil](mechanics.md#hp-loss-and-recovery) give one third of 28, with the fraction discarded.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew uses Brave Bird. | Mew loses 9 HP. | Mew loses 7 HP. | [1df8af2c][game-1df8af2c] <!-- test health::substitute::player_brave_bird_recoil_on_a_break --> <!-- observed 7, expected 9 --> |
| Opponent. Mew uses Brave Bird. | Mew loses 9 HP. | Mew loses 7 HP. | [1df8af2c][game-1df8af2c] <!-- test health::substitute::opponent_brave_bird_recoil_on_a_break --> <!-- observed 7, expected 9 --> |
| Opponent. Mew uses Double-Edge. | Mew loses 9 HP. | Mew loses 7 HP. | [1df8af2c][game-1df8af2c] <!-- test health::substitute::double_edge_recoil_on_a_break::opponent --> <!-- observed 7, expected 9 --> |
| Player. Mew uses Double-Edge. | Mew loses 9 HP. | Mew loses 7 HP. | [1df8af2c][game-1df8af2c] <!-- test health::substitute::double_edge_recoil_on_a_break::player --> <!-- observed 7, expected 9 --> |
| Opponent. Mew uses Flare Blitz. | Mew loses 9 HP. | Mew loses 7 HP. | [1df8af2c][game-1df8af2c] <!-- test health::substitute::flare_blitz_recoil_on_a_break::opponent --> <!-- observed 7, expected 9 --> |
| Player. Mew uses Flare Blitz. | Mew loses 9 HP. | Mew loses 7 HP. | [1df8af2c][game-1df8af2c] <!-- test health::substitute::flare_blitz_recoil_on_a_break::player --> <!-- observed 7, expected 9 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The same three moves hit a substitute that stays in place. Both sides. | Mew loses one third of the damage, with a minimum of 1 HP. |
| Take Down or Wild Charge breaks the same substitute. Both sides. | Mew loses 7 HP. |
| Brave Bird hits the target directly. The target has 12 HP. | The attacker loses 4 HP. |

## Skill Swap

**Cause.** The [Skill Swap sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1203-L1210) omits `checkhit`. The [swap routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/skill_swap.asm#L1-L26) checks hidden targets and ability restrictions. It writes both abilities even when Protect stops the move.

**Possible correction.** Add `checkhit` before `checkpriority`. Test `wAttackMissed` before the animation and the exchange.

**Local check.** I used a copy of [3298be93][game-3298be93]. A check of the failure flag alone left both failures. With both changes, all seven Skill Swap and Protect tests passed.

In the [tests](../tests/battles/moves/skill_swap.rs), Eevee has Run Away and Koffing has Levitate.
[Skill Swap](https://bulbapedia.bulbagarden.net/wiki/Skill_Swap_(move)) must respect Protect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Ability of Eevee after Koffing uses Protect | Run Away | Levitate | [1df8af2c][game-1df8af2c] <!-- test moves::skill_swap::protect_keeps_the_users_original_ability --> <!-- observed LEVITATE, expected RUN_AWAY --> |
| Ability of Koffing after it uses Protect | Levitate | Run Away | [1df8af2c][game-1df8af2c] <!-- test moves::skill_swap::protect_keeps_the_opponents_original_ability --> <!-- observed RUN_AWAY, expected LEVITATE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Koffing uses Splash. | Eevee gets Levitate. |
| Koffing uses Splash. | Koffing gets Run Away. |

**Diagnostic data.** The game shows `Foe Koffing protected itself!` before `The battlers swapped abilities!`.

## Sleep Talk

**Cause.** The [first loop](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sleep_talk.asm#L23-L52) stops at the first empty slot. The [next loop](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sleep_talk.asm#L53-L74) reads four flags. This moves the flag for a usable move to the wrong slot.

**Possible correction.** Shift the flags once per slot. Give each empty slot a zero flag.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the loop shifted the flags for all four slots. It skipped the move lookup for empty slots. All 61 Sleep Talk checks in the two groups passed.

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
| Two moves | Swords Dance. Attack +2. | Empty slot 4. Attack 0. | [1df8af2c][game-1df8af2c] <!-- test moves::sleep_talk::uses_the_other_move_during_sleep --> <!-- observed 0, expected 2 --> |
| Three moves, with Dig in slot 3 | Swords Dance. Attack +2. | Dig. Attack 0. | [1df8af2c][game-1df8af2c] <!-- test moves::sleep_talk::uses_the_only_eligible_move_in_three_slots --> <!-- observed 0, expected 2 --> |
| Player. 2 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_two_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 2 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 3 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_two_moves_talk_in_2_dance_in_1 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 3 contains Dig. Dig fails. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_three_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_three_moves_talk_in_1_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_three_moves_talk_in_2_dance_in_1 --> <!-- observed Sleep Talk repeated at least three times --> |
| Player. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_three_moves_talk_in_2_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 2 contains Dig. Dig fails. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_three_moves_talk_in_3_dance_in_1 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 2. | Slot 2. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::player_three_moves_talk_in_3_dance_in_2 --> <!-- observed Sleep Talk repeated at least three times --> |
| Opponent. 2 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_two_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 2 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 3 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_two_moves_talk_in_2_dance_in_1 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 3 contains Dig. Dig fails. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_three_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_three_moves_talk_in_1_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_three_moves_talk_in_2_dance_in_1 --> <!-- observed Sleep Talk repeated at least three times --> |
| Opponent. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_three_moves_talk_in_2_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 2 contains Dig. Dig fails. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_three_moves_talk_in_3_dance_in_1 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 2. | Slot 2. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [1df8af2c][game-1df8af2c] <!-- test status::sleep_talk::opponent_three_moves_talk_in_3_dance_in_2 --> <!-- observed Sleep Talk repeated at least three times --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Four moves, with Dig and Fly in slots 3 and 4 | Sleep Talk selects Swords Dance. Attack increases by two stages. |
| The user is awake | Attack stays at stage 0. |
| Four moves on either side. All 12 pairs of slots per side. | Sleep Talk calls Swords Dance. Attack increases by two stages. Only Sleep Talk loses PP. |
| Swords Dance has 0 PP or 1 PP. | Sleep Talk can call Swords Dance. The PP of Swords Dance do not change. |
| Only Dig, Fly, and Metronome, Sketch, or Solar Beam are available. | Sleep Talk fails. |
| The user wakes on this turn. | Sleep Talk cannot increase Attack. |

The battle menus gave the same three selections.

## Level Ball

**Cause.** The [Level Ball routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L408-L427) doubles the target level twice in an 8-bit register. At level 64, the second addition gives 256. Only 0 remains in the register. The last comparison gives an extra multiplier of two.

**Possible correction.** Insert `ret c` immediately after the [second call to DoLevelBallMultiplier](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L418-L420). The carry flag shows that four times the target level exceeds 255. The player cannot reach that level.

**Local check.** All 20 Level Ball tests passed with the carry check on a copy of [b5bea1b3][game-b5bea1b3]. The four checks below also passed on [3298be93][game-3298be93] and [18e2f134][game-18e2f134].

The [tests](../tests/battles/bag/level_ball.rs) use an Eevee at full HP. With a Poké Ball, the rate is 15.
The [generation VII rule](https://wiki.pokemonwiki.com/wiki/レベルボール), revision 730088, requires a higher level for the first increase.
At twice the target level, the multiplier is four. At four times the target level, it is eight.
At level 89, four times the level is 356. The low byte is 100. At level 90, the low byte is 104.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Mew at level 64. Eevee at level 64. | Rate 15. | Rate 30. | [1df8af2c][game-1df8af2c] <!-- test bag::level_ball::equal_levels_give_no_bonus_at_level_64 --> <!-- observed Some(30), expected Some(15) --> |
| Mew at level 63. Eevee at level 64. | Rate 15. | Rate 30. | [1df8af2c][game-1df8af2c] <!-- test bag::level_ball::level_63_gets_no_bonus_against_level_64 --> <!-- observed Some(30), expected Some(15) --> |
| Mew at level 65. Eevee at level 64. | Rate 30. | Rate 60. | [1df8af2c][game-1df8af2c] <!-- test bag::level_ball::level_65_doubles_the_rate_against_level_64 --> <!-- observed Some(60), expected Some(30) --> |
| Mew at level 100. Eevee at level 89. | Rate 30. | Rate 60. | [1df8af2c][game-1df8af2c] <!-- test bag::level_ball::level_100_doubles_the_rate_against_level_89 --> <!-- observed Some(60), expected Some(30) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Both members at level 63. | Rate 15. |
| Mew at level 64. Eevee at level 63. | Rate 30. |
| Mew at level 100. Eevee at level 90. | Rate 30. |
| Both members at level 64. Use a Poké Ball. | Rate 15. |
| Eevee at level 10. Mew at level 20 or 21. | Rate 60. |
| Eevee at level 10. Mew at levels 40 to 43. | Rate 120. |

## Trainer switch choices

**Cause.** The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/ai/switch.asm#L48-L63) scores the reserve with `wBaseType`. [GetAbility](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/pokemon.asm#L240-L284) preserves the previous base data. The score can therefore use the types of a different member.

**Possible correction.** Load the base data for each candidate species and form before the type check.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the switch routine set the form and called `GetBaseData` before it scored each candidate. All 11 tests for reserve selection passed.

The [replacement tests](../tests/battles/ai/reserves.rs) give both reserves Tackle.
The first opponent faints. One reserve resists the attack. The other reserve has a double weakness.
The [type chart](https://pokemondb.net/type) gives these type effects.

The voluntary switch test uses Cal against Charizard. Parasect has Tackle. Golem has Rock Slide.
The seed selects the random values for the decision.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Charmander defeats Eevee with Ember. | Golem enters from slot 3. | Parasect enters from slot 2. | [1df8af2c][game-1df8af2c] <!-- test ai::reserves::fire_selects_resistant_golem_in_slot_three --> <!-- observed PARASECT, expected GOLEM --> |
| Squirtle defeats Eevee with Water Gun. | Parasect enters from slot 3. | Golem enters from slot 2. | [1df8af2c][game-1df8af2c] <!-- test ai::reserves::water_selects_resistant_parasect_in_slot_three --> <!-- observed GOLEM, expected PARASECT --> |
| Cal can switch before the attack. The seed is 1. | Cal selects Golem in slot 2. | Parasect uses Tackle. | [1df8af2c][game-1df8af2c] <!-- test ai::reserves::switches_out_of_a_double_weakness_for_a_resistant_target --> <!-- observed Some(Move(TACKLE)), expected Some(Switch(2)) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Golem is in slot 2 after Ember. | Golem enters the battle. |
| Parasect is in slot 2 after Water Gun. | Parasect enters the battle. |
| Cal has the same team. The seed is 2. | Parasect uses Tackle. |
| Cal has two Parasect with Tackle. The seed is 1. | The first Parasect stays in battle. |

**Earlier comparison.**

A test build of [8d20fd09][game-8d20fd09] used `GetBaseData` for the species and form of each candidate.
All 41 selected AI tests for switches, moves, and status passed on that build.

## Maximum HP in the catch rate

**Cause.** The [division step](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L86-L111) reduces maximum HP to one byte. It discards the fractions in 461 ÷ 2 and 651 ÷ 4. The smaller divisor increases the catch rate.

**Possible correction.** Keep the full value of maximum HP until division is complete. Keep the same output location for the quotient.

**Local check.** I used a copy of [3298be93][game-3298be93]. The comparison used the full divisor and the correct location for the critical capture input. All 78 rate, shake, and critical capture checks passed.

The [capture tests](../tests/battles/capture/rate.rs) use a Poké Ball on a healthy level 100 target with 1 HP.
[Snorlax](https://www.polisheddex.app/pokemon/snorlax) has a base catch rate of 25.
[Blissey](https://www.polisheddex.app/pokemon/blissey) has a base catch rate of 30.
For these tests, the [formula](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L1-L8) is `floor((3 × maximum HP − 2) × base rate / (3 × maximum HP))`.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Snorlax has 461 maximum HP. | The rate is 24. | The rate is 25. | [1df8af2c][game-1df8af2c] <!-- test capture::rate::one_hp_with_an_odd_maximum_above_255_stays_below_the_base_rate --> <!-- observed Some(25), expected Some(24) --> |
| Snorlax has 461 maximum HP. The four rolls are 0, 0, 0, and 164. | The fourth check fails at the limit of 164. The battle continues. | The limit is 165. The game catches Snorlax. | [1df8af2c][game-1df8af2c] <!-- test capture::rate::odd_maximum_rejects_the_first_bad_shake --> <!-- observed Caught, expected InProgress --> |
| Blissey has 651 maximum HP. | The rate is 29. | The rate is 30. | [1df8af2c][game-1df8af2c] <!-- test capture::rate::one_hp_with_a_maximum_of_651_uses_the_full_divisor --> <!-- observed Some(30), expected Some(29) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Snorlax has 462 maximum HP. The last roll is 164. | The rate is 24. Snorlax escapes from the ball. |
| Snorlax has 461 or 462 maximum HP. The last roll is 163. | The game catches Snorlax. |
| Blissey has 652 maximum HP. | The rate is 29. |
| Snorlax has 235 maximum HP. | The rate is 24. |

## Choice items and the selected move

**Cause.** Register C contains the selected slot when [SetChoiceLock](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1203-L1225) starts. The [item check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6575-L6616) replaces it with the item parameter. The game saves that parameter plus one as the slot. The [items](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L411-L415) use the [stat numbers](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/battle_constants.asm#L61-L67) 0, 2, and 3.

**Possible correction.** Keep the move slot until the item check ends. Restore C before the game writes the slot. Preserve the Encore count in the low four bits.

**Local check.** I used a copy of [3298be93][game-3298be93]. With this change and the two changes below, all 81 failed move selection checks passed. All 78 checks for Struggle, Encore, and Disable passed. This count includes the affected Struggle checks.

The [slot tests](../tests/battles/locks/slots.rs) put Tackle in each of the four slots. Primeape uses Tackle once. The last two result columns give the next available move.
An empty slot can force Struggle even when Tackle has PP. The [Choice Scarf article](https://wiki.pokemonwiki.com/wiki/こだわりスカーフ), revision 724455, gives the selection rule.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Opponent. Choice Band. Tackle in slot 2. | Only Tackle. | Only Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::band_keeps_tackle_in_slot_2::opponent --> <!-- observed [Move(WATER_GUN)], expected [Move(TACKLE)] --> |
| Player. Choice Band. Tackle in slot 2. | Only Tackle. | Only Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::band_keeps_tackle_in_slot_2::player --> <!-- observed [Move(WATER_GUN)], expected [Move(TACKLE)] --> |
| Opponent. Choice Band. Tackle in slot 3. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::band_keeps_tackle_in_slot_3::opponent --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Player. Choice Band. Tackle in slot 3. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::band_keeps_tackle_in_slot_3::player --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Opponent. Choice Band. Tackle in slot 4. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::band_keeps_tackle_in_slot_4::opponent --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Choice Band. Tackle in slot 4. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::band_keeps_tackle_in_slot_4::player --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Opponent. Choice Scarf. Tackle in slot 1. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::scarf_keeps_tackle_in_slot_1::opponent --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Player. Choice Scarf. Tackle in slot 1. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::scarf_keeps_tackle_in_slot_1::player --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Opponent. Choice Scarf. Tackle in slot 2. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::scarf_keeps_tackle_in_slot_2::opponent --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Player. Choice Scarf. Tackle in slot 2. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::scarf_keeps_tackle_in_slot_2::player --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Opponent. Choice Scarf. Tackle in slot 4. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::scarf_keeps_tackle_in_slot_4::opponent --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Player. Choice Scarf. Tackle in slot 4. | Only Tackle. | Only Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::scarf_keeps_tackle_in_slot_4::player --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Opponent. Choice Specs. Tackle in slot 1. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::specs_keeps_tackle_in_slot_1::opponent --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Choice Specs. Tackle in slot 1. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::specs_keeps_tackle_in_slot_1::player --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Opponent. Choice Specs. Tackle in slot 2. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::specs_keeps_tackle_in_slot_2::opponent --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Choice Specs. Tackle in slot 2. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::specs_keeps_tackle_in_slot_2::player --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Opponent. Choice Specs. Tackle in slot 3. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::specs_keeps_tackle_in_slot_3::opponent --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Choice Specs. Tackle in slot 3. | Only Tackle. | Only Splash. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::specs_keeps_tackle_in_slot_3::player --> <!-- observed [Move(SPLASH)], expected [Move(TACKLE)] --> |
| Opponent. Choice Band. Smeargle uses Splash in slot 3. | The menu blocks Tackle. | The menu permits Tackle. | [1df8af2c][game-1df8af2c] <!-- test copying::sketch::splash_keeps_the_choice_band_lock::opponent --> <!-- observed true, expected false --> |
| Player. Choice Band. Smeargle uses Splash in slot 3. | The menu blocks Tackle. | The menu permits Tackle. | [1df8af2c][game-1df8af2c] <!-- test copying::sketch::splash_keeps_the_choice_band_lock::player --> <!-- observed true, expected false --> |
| Player. Choice Scarf. The user selects Tackle again. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test items::choice_scarf::can_repeat_the_first_move --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Player. Choice Specs. The user selects Tackle again. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test items::choice_specs::can_repeat_the_first_move --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Player. Choice Band. Aqua Tail hits. | Only Aqua Tail. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::band_locks_a_hit --> <!-- observed [Move(WATER_GUN)], expected [Move(AQUA_TAIL)] --> |
| Player. Choice Band. Aqua Tail misses. | Only Aqua Tail. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::band_locks_a_miss --> <!-- observed [Move(WATER_GUN)], expected [Move(AQUA_TAIL)] --> |
| Player. Choice Band. Protect blocks Aqua Tail. | Only Aqua Tail. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::band_locks_an_attack_into_protect --> <!-- observed [Move(WATER_GUN)], expected [Move(AQUA_TAIL)] --> |
| Opponent. Choice Band. The user thaws and uses Tackle. | Only Tackle. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::band_locks_the_move_after_a_thaw --> <!-- observed Some(Move(WATER_GUN)), expected Some(Move(TACKLE)) --> |
| Player. Choice Band. The paralyzed user uses Tackle. | Only Tackle. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::band_locks_the_move_if_paralysis_permits_the_attack --> <!-- observed Some(Move(WATER_GUN)), expected Some(Move(TACKLE)) --> |
| Opponent. Choice Band. The user wakes up and uses Tackle. | Only Tackle. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::opponent_band_locks_the_move_on_waking --> <!-- observed Some(Move(WATER_GUN)), expected Some(Move(TACKLE)) --> |
| Opponent. Choice Band. The user avoids a flinch and uses Tackle. | Only Tackle. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::opponent_band_locks_the_move_without_a_flinch --> <!-- observed Some(Move(WATER_GUN)), expected Some(Move(TACKLE)) --> |
| Opponent. Choice Scarf. The user wakes up and uses Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::opponent_scarf_locks_the_move_on_waking --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Opponent. Choice Specs. The user wakes up and uses Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::opponent_specs_locks_the_move_on_waking --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Player. Choice Band. The user wakes up and uses Tackle. | Only Tackle. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::player_band_locks_the_move_on_waking --> <!-- observed Some(Move(WATER_GUN)), expected Some(Move(TACKLE)) --> |
| Player. Choice Band. The user avoids a flinch and uses Tackle. | Only Tackle. | Water Gun. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::player_band_locks_the_move_without_a_flinch --> <!-- observed Some(Move(WATER_GUN)), expected Some(Move(TACKLE)) --> |
| Player. Choice Scarf. The user wakes up and uses Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::player_scarf_locks_the_move_on_waking --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Player. Choice Specs. The user wakes up and uses Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::player_specs_locks_the_move_on_waking --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Player. Choice Scarf. Aqua Tail hits. | Only Aqua Tail. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::scarf_locks_a_hit --> <!-- observed [Move(STRUGGLE)], expected [Move(AQUA_TAIL)] --> |
| Player. Choice Scarf. Aqua Tail misses. | Only Aqua Tail. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::scarf_locks_a_miss --> <!-- observed [Move(STRUGGLE)], expected [Move(AQUA_TAIL)] --> |
| Player. Choice Scarf. Protect blocks Aqua Tail. | Only Aqua Tail. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::scarf_locks_an_attack_into_protect --> <!-- observed [Move(STRUGGLE)], expected [Move(AQUA_TAIL)] --> |
| Player. Choice Specs. Aqua Tail hits. | Only Aqua Tail. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::specs_locks_a_hit --> <!-- observed [Move(STRUGGLE)], expected [Move(AQUA_TAIL)] --> |
| Player. Choice Specs. Aqua Tail misses. | Only Aqua Tail. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::specs_locks_a_miss --> <!-- observed [Move(STRUGGLE)], expected [Move(AQUA_TAIL)] --> |
| Player. Choice Specs. Protect blocks Aqua Tail. | Only Aqua Tail. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::specs_locks_an_attack_into_protect --> <!-- observed [Move(STRUGGLE)], expected [Move(AQUA_TAIL)] --> |
| Opponent. Choice Scarf. Trick gives the item before Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::exchange::opponent_scarf_received_before_tackle_locks_tackle --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Opponent. Choice Specs. Trick gives the item before Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::exchange::opponent_specs_received_before_tackle_locks_tackle --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Player. Choice Scarf. Trick gives the item before Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::exchange::player_scarf_received_before_tackle_locks_tackle --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Player. Choice Specs. Trick gives the item before Tackle. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::exchange::player_specs_received_before_tackle_locks_tackle --> <!-- observed Some(Move(STRUGGLE)), expected Some(Move(TACKLE)) --> |
| Opponent. Choice Band. Tackle has 1 PP left. | Only Tackle. | Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::opponent_band_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Opponent. Choice Band. Tackle has 0 PP left. | Only Struggle. | Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::opponent_band_requires_struggle_when_the_locked_move_is_empty --> <!-- observed [Move(GROWL)], expected [Move(STRUGGLE)] --> |
| Opponent. Choice Scarf. Tackle has 1 PP left. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::opponent_scarf_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(STRUGGLE)], expected [Move(TACKLE)] --> |
| Opponent. Choice Specs. Tackle has 1 PP left. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::opponent_specs_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(STRUGGLE)], expected [Move(TACKLE)] --> |
| Player. Choice Band. Tackle has 1 PP left. | Only Tackle. | Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::player_band_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(GROWL)], expected [Move(TACKLE)] --> |
| Player. Choice Band. Tackle has 0 PP left. | Only Struggle. | Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::player_band_requires_struggle_when_the_locked_move_is_empty --> <!-- observed [Move(GROWL)], expected [Move(STRUGGLE)] --> |
| Player. Choice Scarf. Tackle has 1 PP left. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::player_scarf_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(STRUGGLE)], expected [Move(TACKLE)] --> |
| Player. Choice Specs. Tackle has 1 PP left. | Only Tackle. | Struggle. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::player_specs_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(STRUGGLE)], expected [Move(TACKLE)] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Tackle in slot 1 with Choice Band, slot 3 with Choice Scarf, or slot 4 with Choice Specs. Both sides. | Only Tackle is available. |
| Anger Point and no item. Each slot on each side. | All four moves are available. |
| Trick gives the item after Tackle. | The user can select Water Gun. |

## Gorilla Tactics and move selection

**Cause.** [SetChoiceLock](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1203-L1225) checks only for a Choice item. It does not save the slot for Gorilla Tactics. The [move menu](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L5717-L5722) checks the ability but has no slot to use.

**Possible correction.** Save the selected slot when the user has Gorilla Tactics or a Choice item. Do this when the move uses PP.

**Local check.** I used a copy of [3298be93][game-3298be93]. The [move selection comparison](#choice-items-and-the-selected-move) restored the restriction in all 22 checks.

These [tests](../tests/battles/locks/choice.rs) use Primeape without a held item. The [Gorilla Tactics article](https://wiki.pokemonwiki.com/wiki/ごりむちゅう), revision 679075, gives the restriction. The [PP checks](../tests/battles/locks/struggle.rs) also verify the change to Struggle.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Primeape uses Tackle. | Only Tackle. | Tackle and Splash. | [1df8af2c][game-1df8af2c] <!-- test abilities::gorilla_tactics::cannot_select_a_different_move --> <!-- observed [Move(TACKLE), Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Aqua Tail hits. | Only Aqua Tail. | Water Gun and Aqua Tail. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::gorilla_tactics_locks_a_hit --> <!-- observed [Move(WATER_GUN), Move(AQUA_TAIL)], expected [Move(AQUA_TAIL)] --> |
| Player. Aqua Tail misses. | Only Aqua Tail. | Water Gun and Aqua Tail. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::gorilla_tactics_locks_a_miss --> <!-- observed [Move(WATER_GUN), Move(AQUA_TAIL)], expected [Move(AQUA_TAIL)] --> |
| Player. Protect blocks Aqua Tail. | Only Aqua Tail. | Water Gun and Aqua Tail. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::gorilla_tactics_locks_an_attack_into_protect --> <!-- observed [Move(WATER_GUN), Move(AQUA_TAIL)], expected [Move(AQUA_TAIL)] --> |
| Opponent. The user thaws and uses Tackle. | Only Tackle. | Water Gun and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::gorilla_tactics_locks_the_move_after_a_thaw --> <!-- observed 2, expected 1 --> |
| Player. The paralyzed user uses Tackle. | Only Tackle. | Water Gun and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::gorilla_tactics_locks_the_move_if_paralysis_permits_the_attack --> <!-- observed 2, expected 1 --> |
| Opponent. The user wakes up and uses Tackle. | Only Tackle. | Water Gun and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::opponent_gorilla_tactics_locks_the_move_on_waking --> <!-- observed 2, expected 1 --> |
| Opponent. The user avoids a flinch and uses Tackle. | Only Tackle. | Water Gun and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::opponent_gorilla_tactics_locks_the_move_without_a_flinch --> <!-- observed 2, expected 1 --> |
| Player. The user wakes up and uses Tackle. | Only Tackle. | Water Gun and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::player_gorilla_tactics_locks_the_move_on_waking --> <!-- observed 2, expected 1 --> |
| Player. The user avoids a flinch and uses Tackle. | Only Tackle. | Water Gun and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::choice::player_gorilla_tactics_locks_the_move_without_a_flinch --> <!-- observed 2, expected 1 --> |
| Opponent. Tackle in slot 1. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_1::opponent --> <!-- observed [Move(TACKLE), Move(WATER_GUN), Move(GROWL), Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Tackle in slot 1. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_1::player --> <!-- observed [Move(TACKLE), Move(WATER_GUN), Move(GROWL), Move(SPLASH)], expected [Move(TACKLE)] --> |
| Opponent. Tackle in slot 2. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_2::opponent --> <!-- observed [Move(WATER_GUN), Move(TACKLE), Move(GROWL), Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Tackle in slot 2. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_2::player --> <!-- observed [Move(WATER_GUN), Move(TACKLE), Move(GROWL), Move(SPLASH)], expected [Move(TACKLE)] --> |
| Opponent. Tackle in slot 3. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_3::opponent --> <!-- observed [Move(GROWL), Move(WATER_GUN), Move(TACKLE), Move(SPLASH)], expected [Move(TACKLE)] --> |
| Player. Tackle in slot 3. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_3::player --> <!-- observed [Move(GROWL), Move(WATER_GUN), Move(TACKLE), Move(SPLASH)], expected [Move(TACKLE)] --> |
| Opponent. Tackle in slot 4. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_4::opponent --> <!-- observed [Move(SPLASH), Move(WATER_GUN), Move(GROWL), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Player. Tackle in slot 4. | Only Tackle. | All four moves are available. | [1df8af2c][game-1df8af2c] <!-- test locks::slots::gorilla_tactics_keeps_tackle_in_slot_4::player --> <!-- observed [Move(SPLASH), Move(WATER_GUN), Move(GROWL), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Opponent. Tackle has 1 PP left. | Only Tackle. | Growl and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::opponent_gorilla_tactics_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(GROWL), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Opponent. Tackle has 0 PP left. | Only Struggle. | Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::opponent_gorilla_tactics_requires_struggle_when_the_locked_move_is_empty --> <!-- observed [Move(GROWL)], expected [Move(STRUGGLE)] --> |
| Player. Tackle has 1 PP left. | Only Tackle. | Growl and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::player_gorilla_tactics_allows_the_last_pp_of_the_locked_move --> <!-- observed [Move(GROWL), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Player. Tackle has 0 PP left. | Only Struggle. | Growl. | [1df8af2c][game-1df8af2c] <!-- test locks::struggle::player_gorilla_tactics_requires_struggle_when_the_locked_move_is_empty --> <!-- observed [Move(GROWL)], expected [Move(STRUGGLE)] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Sleep, freeze, full paralysis, or a flinch stops the first attack. | The other move stays available. |
| Primeape has Anger Point and no item. | Primeape can select a different move. |

## Choice items after Imposter

**Cause.** The [PP routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1191-L1198) returns early for a transformed member. This prevents the update of party PP. It also skips the first move selection.

**Possible correction.** Record the selected slot after the active PP decrease and before the check for Transform. Leave the original party PP unchanged.

**Local check.** I used a copy of [3298be93][game-3298be93]. All six item checks passed in the [move selection comparison](#choice-items-and-the-selected-move).

In the [Imposter tests](../tests/battles/locks/imposter.rs), Ditto copies Splash and Tackle from Eevee. Tackle has 4 PP after use. Ditto still holds the item. See the [Transform article](https://wiki.pokemonwiki.com/wiki/へんしん), revision 711340.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Opponent. Ditto holds Choice Band. | Only Tackle. | Splash and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::imposter::band_keeps_the_copied_tackle::opponent --> <!-- observed [Move(SPLASH), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Player. Ditto holds Choice Band. | Only Tackle. | Splash and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::imposter::band_keeps_the_copied_tackle::player --> <!-- observed [Move(SPLASH), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Opponent. Ditto holds Choice Scarf. | Only Tackle. | Splash and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::imposter::scarf_keeps_the_copied_tackle::opponent --> <!-- observed [Move(SPLASH), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Player. Ditto holds Choice Scarf. | Only Tackle. | Splash and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::imposter::scarf_keeps_the_copied_tackle::player --> <!-- observed [Move(SPLASH), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Opponent. Ditto holds Choice Specs. | Only Tackle. | Splash and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::imposter::specs_keep_the_copied_tackle::opponent --> <!-- observed [Move(SPLASH), Move(TACKLE)], expected [Move(TACKLE)] --> |
| Player. Ditto holds Choice Specs. | Only Tackle. | Splash and Tackle. | [1df8af2c][game-1df8af2c] <!-- test locks::imposter::specs_keep_the_copied_tackle::player --> <!-- observed [Move(SPLASH), Move(TACKLE)], expected [Move(TACKLE)] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Ditto has no item. Both sides. | Splash and Tackle are available. |

## Toxic Spikes and grounded members

**Cause.** The [type check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L553-L588) sets the zero flag for a Poison type. The [removal routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3401-L3411) returns on that flag. It removes layers for other types before the [poison check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3437-L3453).

**Possible correction.** Change `ret z` to `ret nz` after the type check. Keep the check for a grounded member with Heavy Boots.

**Local check.** I used a copy of [3298be93][game-3298be93]. With the return condition corrected, all 27 checks in this table passed.

A grounded Poison type must remove [Toxic Spikes](https://wiki.pokemonwiki.com/wiki/どくびし_%28場の状態%29), even with [Heavy Boots](https://wiki.pokemonwiki.com/wiki/あつぞこブーツ).
One layer gives poison. Two layers give bad poison.
The [boots tests](../tests/battles/hazards/boots.rs) check removal before the next switch.
The [Safeguard tests](../tests/battles/screens/indirect.rs) check that the layers stay on the field.
A healthy member alone cannot show that the protection worked.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Bulbasaur with Heavy Boots. One layer. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::a_grounded_poison_type_with_boots_removes_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Bulbasaur with Heavy Boots. Two layers. | No layers remain. | Both layers remain. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::a_poison_type_with_boots_removes_both_layers --> <!-- observed 2, expected 0 --> |
| Bulbasaur with Heavy Boots. Check the field before Magikarp returns. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::the_next_member_stays_healthy_after_absorption_with_boots --> <!-- observed 1, expected 0 --> |
| Bulbasaur without Heavy Boots. One layer. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::a_grounded_poison_type_without_boots_removes_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Bulbasaur without Heavy Boots. Two layers. | No layers remain. | Both layers remain. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::a_poison_type_without_boots_removes_both_layers --> <!-- observed 2, expected 0 --> |
| Bulbasaur without Heavy Boots. Check the field before Magikarp returns. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::the_next_member_stays_healthy_after_absorption_without_boots --> <!-- observed 1, expected 0 --> |
| Eevee has Heavy Boots. | One layer remains. | No layers remain. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::a_non_poison_type_with_boots_leaves_the_layer --> <!-- observed 0, expected 1 --> |
| Magikarp returns after Bulbasaur with Air Balloon. | Magikarp gets poison. | Magikarp stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::boots::the_next_member_is_poisoned_if_the_layer_stays --> <!-- observed Healthy, expected Poison --> |
| Koffing has Stench. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::grounded::a_poison_type_without_levitate_absorbs_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Koffing has Levitate and Iron Ball. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::grounded::an_iron_ball_grounds_a_poison_type_with_levitate --> <!-- observed 1, expected 0 --> |
| Koffing enters both hazards. Check Toxic Spikes first. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::grounded::absorption_leaves_ordinary_spikes_on_the_field --> <!-- observed 1, expected 0 --> |
| Steelix enters the battle. | One layer remains. | No layers remain. | [1df8af2c][game-1df8af2c] <!-- test hazards::grounded::a_steel_type_leaves_toxic_spikes_on_the_field --> <!-- observed 0, expected 1 --> |
| Pidgey has Iron Ball. | Pidgey gets poison. | Pidgey stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::grounded::an_iron_ball_exposes_a_flying_type_to_toxic_spikes --> <!-- observed Healthy, expected Poison --> |
| Eevee has no Air Balloon. | Eevee gets poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::grounded::toxic_spikes_poison_the_same_member_without_a_balloon --> <!-- observed Healthy, expected Poison --> |
| Mold Breaker and Roar force in Koffing with Levitate. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test hazards::mold_breaker::mold_breaker_roar_permits_absorption_despite_levitate --> <!-- observed 1, expected 0 --> |
| Pineco sets one layer. Eevee has no boots. | Eevee gets poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test items::heavy_boots::toxic_spikes_poison_a_target_without_boots --> <!-- observed Healthy, expected Poison --> |
| Tentacool sets one layer. Bulbasaur enters. | No layers remain. | One layer remains. | [1df8af2c][game-1df8af2c] <!-- test moves::toxic_spikes::grounded_poison_type_absorbs_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Tentacool sets one layer. Eevee enters. | Eevee gets poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test moves::toxic_spikes::one_toxic_spikes_layer_poisons --> <!-- observed Healthy, expected Poison --> |
| Tentacool sets two layers. Eevee enters. | Eevee gets bad poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test moves::toxic_spikes::two_toxic_spikes_layers_badly_poison --> <!-- observed Healthy, expected Toxic --> |
| Player. Safeguard protects Eevee. Check the single layer. | One layer remains. | No layers remain. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::player_safeguard_stops_one_layer_of_toxic_spikes --> <!-- observed 0, expected 1 --> |
| Player. Safeguard protects Eevee. Check both layers. | Both layers remain. | No layers remain. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::player_safeguard_stops_two_layers_of_toxic_spikes --> <!-- observed 0, expected 2 --> |
| Player. One layer without Safeguard. | Eevee gets poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::player_one_layer_can_poison_the_reserve --> <!-- observed Healthy, expected Poison --> |
| Player. Two layers without Safeguard. | Eevee gets bad poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::player_two_layers_can_badly_poison_the_reserve --> <!-- observed Healthy, expected Toxic --> |
| Opponent. Safeguard protects Eevee. Check the single layer. | One layer remains. | No layers remain. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::opponent_safeguard_stops_one_layer_of_toxic_spikes --> <!-- observed 0, expected 1 --> |
| Opponent. Safeguard protects Eevee. Check both layers. | Both layers remain. | No layers remain. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::opponent_safeguard_stops_two_layers_of_toxic_spikes --> <!-- observed 0, expected 2 --> |
| Opponent. One layer without Safeguard. | Eevee gets poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::opponent_one_layer_can_poison_the_reserve --> <!-- observed Healthy, expected Poison --> |
| Opponent. Two layers without Safeguard. | Eevee gets bad poison. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::opponent_two_layers_can_badly_poison_the_reserve --> <!-- observed Healthy, expected Toxic --> |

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

**Cause.** The [removal routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3401-L3411) clears the layers before Abra can get poison. The [status routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3476-L3487) also permits Synchronize for some entries.

**Possible correction.** Correct the [type check](#toxic-spikes-and-grounded-members) first. Use `PostStatus` for poison from Toxic Spikes, including entry after Roar.

**Local check.** I used a copy of [3298be93][game-3298be93]. After the type correction alone, Abra got poison and the one-layer check also gave Eevee poison. With both changes, all 66 hazard checks passed.

The [tests](../tests/battles/hazards/synchronize.rs) check the status of Abra first.
[Synchronize](https://wiki.pokemonwiki.com/wiki/シンクロ) must leave Eevee healthy when Toxic Spikes cause poison, even after Roar.
On the reference game, [the layers disappear](#toxic-spikes-and-grounded-members) too soon.
The six tests that check Eevee stop at the check for Abra.
A healthy Eevee does not show that Synchronize works.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| One layer. Check Abra on entry. | Abra gets poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::one_layer_poisons_the_new_member --> <!-- observed Healthy, expected Poison --> |
| Two layers. Check Abra on entry. | Abra gets bad poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::two_layers_badly_poison_the_new_member --> <!-- observed Healthy, expected Toxic --> |
| One layer. Synchronize. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::one_layer_does_not_poison_the_opposing_lead --> <!-- observed Healthy, expected Poison --> |
| One layer. Magic Guard. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::one_layer_without_synchronize_leaves_the_opposing_lead_healthy --> <!-- observed Healthy, expected Poison --> |
| Two layers. Synchronize. Check Abra before Eevee. | Abra gets bad poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::two_layers_do_not_return_bad_poison --> <!-- observed Healthy, expected Toxic --> |
| Two layers. Magic Guard. Check Abra before Eevee. | Abra gets bad poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::two_layers_without_synchronize_leave_the_opposing_lead_healthy --> <!-- observed Healthy, expected Toxic --> |
| Roar. Synchronize. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::a_forced_switch_does_not_poison_the_roar_user --> <!-- observed Healthy, expected Poison --> |
| Roar. Magic Guard. Check Abra before Eevee. | Abra gets poison. | Abra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::a_forced_switch_without_synchronize_leaves_the_roar_user_healthy --> <!-- observed Healthy, expected Poison --> |

The [direct Toxic test](#synchronize-and-the-random-check) also fails. Abra gets bad poison. Machop stays healthy.

| Control that passed | Expected and actual result |
| --- | --- |
| Machop uses Toxic on Abra with Magic Guard. | Machop stays healthy. |

**Earlier games.** On [8d20fd09][game-8d20fd09] and [d3ee73c3](https://github.com/Rangi42/polishedcrystal/commit/d3ee73c334fb24dc7733f87a998be1ebab8b4880), Abra got the expected status in all eight tests.
In three tests, Synchronize also gave Eevee a status condition. The other five tests passed.
On the next commit, [b6744ac4](https://github.com/Rangi42/polishedcrystal/commit/b6744ac49636413249c18bd546261e1b503e4f0c), all eight tests failed at the check for Abra.

**Comparison build.** A copy of [18e2f134][game-18e2f134] with only the type check corrected gave Abra the expected status.
All three checks with Magic Guard then passed.
With Synchronize, Eevee got poison from one layer and after Roar.
Eevee got bad poison from two layers.
The expected result in all three cases was a healthy Eevee.

## Sunlight and move accuracy

**Cause.** The [Thunder sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L2026-L2043) runs `checkhit` before `thunderaccuracy`. [Hurricane](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/moves.asm#L307) uses a different sequence. The [shared weather check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2317-L2339) omits the sunlight penalty.

**Possible correction.** Set the base accuracy of both moves to 50 in sunlight before the hit check. Include sunlight from Mega Sol.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the shared hit check set the base accuracy to 50 for Thunder and Hurricane in sunlight. All 41 weather accuracy tests passed. This includes Mega Sol and Cloud Nine.

The [weather tests](../tests/battles/accuracy/weather.rs) use [Dragonite](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L3240-L3262) with Sunny Day.
Golduck has Damp.
[Thunder](https://bulbapedia.bulbagarden.net/wiki/Thunder_(move)#Effect) and [Hurricane](https://bulbapedia.bulbagarden.net/wiki/Hurricane_(move)#Effect) have a base accuracy of 50 in sunlight.
The tests with [Mega Sol](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L104) give the same moves to Meganium to check the ability.
These tests do not check which moves Meganium can learn.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Thunder with Sunny Day. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::thunder_misses_on_50_in_sunlight --> <!-- observed 70, expected 50 --> |
| Thunder with Sunny Day and an accuracy stage of −1. | Roll 37 misses. The limit is 37. | Roll 37 hits. The limit is 52. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::thunder_uses_the_accuracy_drop_in_sunlight --> <!-- observed 52, expected 37 --> |
| Thunder with Mega Sol in clear weather. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::thunder_uses_the_sun_limit_with_mega_sol --> <!-- observed 70, expected 50 --> |
| Thunder with Mega Sol in rain. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::thunder_mega_sol_replaces_the_rain_bonus --> <!-- observed 70, expected 50 --> |
| Hurricane with Sunny Day. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::hurricane_misses_on_50_in_sunlight --> <!-- observed 70, expected 50 --> |
| Hurricane with Sunny Day and an accuracy stage of −1. | Roll 37 misses. The limit is 37. | Roll 37 hits. The limit is 52. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::hurricane_uses_the_accuracy_drop_in_sunlight --> <!-- observed 52, expected 37 --> |
| Hurricane with Mega Sol in clear weather. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::hurricane_uses_the_sun_limit_with_mega_sol --> <!-- observed 70, expected 50 --> |
| Hurricane with Mega Sol in rain. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [1df8af2c][game-1df8af2c] <!-- test accuracy::weather::hurricane_mega_sol_replaces_the_rain_bonus --> <!-- observed 70, expected 50 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Dragonite uses either move in sunlight. | Roll 49 hits. |
| Dragonite uses either move in clear weather. | Roll 69 hits. Roll 70 misses. |
| Dragonite uses either move in rain at accuracy stage −6. | The move hits without an accuracy check. |
| Golduck has Cloud Nine in rain. | Roll 69 hits. Roll 70 misses. |
| Golduck has Cloud Nine in sunlight. | The limit is 70. Roll 69 hits. |
| Dragonite uses Blizzard in sunlight. | The limit is 70. Roll 69 hits. |
| Meganium has Overgrow. | The limit is 70 in clear weather. The game skips the check in rain. |

## Parental Bond after a substitute breaks

**Cause.** The [substitute routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4826-L4835) clears the move effect after the first strike. The [second calculation](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4576-L4600) uses the power field of 1. It skips both the level and Super Fang calculations.

**Possible correction.** Keep the original damage rule for the second strike. Use the attacker's level or half the target's current HP, as applicable.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the game kept the level and Super Fang calculations for the second strike. It also used the [change for an intact substitute](#parental-bond-and-an-intact-substitute). All eight checks below passed.

In these [tests](../tests/battles/hits/substitute.rs), Kangaskhan has [Parental Bond](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)#Effect).
The first strike breaks the substitute.
Seismic Toss and Night Shade must remove HP equal to the level of the user.
Super Fang must remove half the current HP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player uses Seismic Toss at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::parental_bond_reaches_the_holder_after_the_break --> <!-- observed 1, expected 50 --> |
| The opponent uses Seismic Toss at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::opponent_seismic_toss_reaches_the_holder_after_the_break --> <!-- observed 1, expected 50 --> |
| Seismic Toss at level 32 breaks the 32 HP substitute. | The second strike removes 32 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::seismic_toss_uses_its_level_after_an_exact_break --> <!-- observed 1, expected 32 --> |
| Seismic Toss at level 33 breaks the 32 HP substitute. | The second strike removes 33 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::seismic_toss_uses_its_level_one_above_the_break --> <!-- observed 1, expected 33 --> |
| The player uses Night Shade at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::night_shade_uses_its_level_after_a_break --> <!-- observed 1, expected 50 --> |
| The opponent uses Night Shade at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::opponent_night_shade_uses_its_level_after_a_break --> <!-- observed 1, expected 50 --> |
| The player uses Super Fang. Eevee has 98 HP. | The second strike removes 49 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::player_super_fang_halves_hp_after_the_break --> <!-- observed 1, expected 49 --> |
| The opponent uses Super Fang. Eevee has 98 HP. | The second strike removes 49 HP. | The second strike removes 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::opponent_super_fang_halves_hp_after_the_break --> <!-- observed 1, expected 49 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Eevee has no substitute. Kangaskhan uses Seismic Toss at level 32, 33, or 50. | The second strike removes 32, 33, or 50 HP, respectively. |
| Mew has no substitute. Kangaskhan uses Night Shade at level 50. | The second strike removes 50 HP. |
| Super Fang hits Eevee at 130 HP without a substitute. | The first strike removes 65 HP. The second strike removes 32 HP. |
| Dragon Rage breaks the substitute. | The second strike removes 40 HP. |
| Kangaskhan has Early Bird and uses Seismic Toss. | One strike breaks the substitute. Eevee loses no HP. |

## Parental Bond and an intact substitute

**Cause.** The [hit routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3283-L3295) returns when a substitute remains. This skips the [second strike check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3433-L3455).

**Possible correction.** Continue to the Parental Bond check after a hit on the substitute. Skip effects that require a hit on the holder.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], a hit on a substitute went to the Parental Bond check. With the [damage change](#parental-bond-after-a-substitute-breaks), all 37 substitute tests and all three strike count tests passed.

The [tests](../tests/battles/hits/substitute.rs) use Kangaskhan against Eevee.
[Parental Bond](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)#Effect) must give the move two strikes.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Seismic Toss at level 31 hits the 32 HP substitute. | Two strikes break the substitute. Eevee keeps 98 HP. | One strike leaves the substitute at 1 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::one_point_short_of_a_break_keeps_the_second_toss_on_the_substitute --> <!-- observed 1, expected 2 --> |
| The player uses Tackle at level 15. | Two strikes hit the substitute. | One strike hits the substitute. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::player_tackle_hits_an_intact_substitute_twice --> <!-- observed 1, expected 2 --> |
| The opponent uses Tackle at level 15. | Two strikes hit the substitute. | One strike hits the substitute. | [1df8af2c][game-1df8af2c] <!-- test hits::substitute::opponent_tackle_hits_an_intact_substitute_twice --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player or opponent uses Tackle without a substitute. | Tackle hits twice. |
| Double Kick breaks the substitute with the first strike. | The second strike removes HP from Eevee. |

## Berserk after the last hit

**Cause.** The [first HP check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1715-L1755) sets the Berserk flag before Berry recovery. The [last hit](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L535-L552) uses that flag after the holder recovers above half HP.

**Possible correction.** Check the final HP after the last hit and Berry recovery. Clear the flag if HP exceeds half of maximum HP.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the last hit checked HP again after recovery. All 34 recovery tests for multiple hits passed. Berserk stayed inactive when the Berry raised HP above half.

[Berserk](https://bulbapedia.bulbagarden.net/wiki/Berserk_(Ability)) uses the final HP after all hits and Berry effects of a multistrike move.
In these [tests](../tests/battles/hits/recovery.rs), half of the maximum HP of Galarian Moltres is 82 HP after rounding.
The Berry restores HP above this limit on the last hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Double Kick and Oran Berry, 76 to 86 HP | No change to Sp. Atk. | +1 stage | [1df8af2c][game-1df8af2c] <!-- test hits::recovery::double_kick_uses_hp_after_the_last_oran_berry --> <!-- observed 1, expected 0 --> |
| Double Kick and Sitrus Berry, 76 to 117 HP | No change to Sp. Atk. | +1 stage | [1df8af2c][game-1df8af2c] <!-- test hits::recovery::double_kick_uses_hp_after_the_last_sitrus_berry --> <!-- observed 1, expected 0 --> |
| Parental Bond, Dragon Rage, and Sitrus Berry, 82 to 123 HP | No change to Sp. Atk. | +1 stage | [1df8af2c][game-1df8af2c] <!-- test hits::recovery::sitrus_berry_on_hit_two_can_prevent_berserk --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Double Kick without a Berry | Moltres has 76 HP. Sp. Atk increases by one stage. |
| Sitrus Berry after the first kick | Moltres has 111 HP after both kicks. Sp. Atk does not change. |
| Sitrus Berry after Tackle | The single hit activates Berserk. Moltres has 112 HP after the Berry. |
| Sitrus Berry after the first hit of Dragon Rage | At 82 final HP, Sp. Atk increases once. At 83 final HP, it does not change. |

## Effects after substitute damage

**Cause.** The [hit routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3283-L3316) tests the remaining substitute. When it breaks, Rattled and both Berries can activate. When it remains, the routine returns before the Air Balloon check.

**Possible correction.** Use the [record for this hit](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1374-L1381) for Rattled, Jaboca Berry, and Rowap Berry. Check Air Balloon even if the substitute remains.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the routine used `CheckSubHit` before the effects on the holder. It still checked Air Balloon. All 25 tests for these effects and 31 contact tests passed.

The [item and ability tests](../tests/battles/hits/shield.rs) use Seismic Toss or Night Shade.
The holder loses no HP when the substitute breaks.
The attack makes no [contact](https://bulbapedia.bulbagarden.net/wiki/Contact) with the holder.
An [Air Balloon](https://bulbapedia.bulbagarden.net/wiki/Air_Balloon) must pop even if the substitute stays in place.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Night Shade and Rattled | No change to the Speed of Magikarp. | +1 stage | [1df8af2c][game-1df8af2c] <!-- test hits::shield::rattled_stays_inactive_with_a_broken_substitute --> <!-- observed 1, expected 0 --> |
| Seismic Toss and Jaboca Berry | Mew loses 0 HP. | Mew loses 21 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::shield::jaboca_stays_inactive_with_a_broken_substitute --> <!-- observed 21, expected 0 --> |
| Night Shade and Rowap Berry | Mew loses 0 HP. | Mew loses 21 HP. | [1df8af2c][game-1df8af2c] <!-- test hits::shield::rowap_stays_inactive_with_a_broken_substitute --> <!-- observed 21, expected 0 --> |
| Seismic Toss leaves 12 HP on the substitute. | The Air Balloon pops. | Eevee keeps the Air Balloon. | [1df8af2c][game-1df8af2c] <!-- test hits::shield::air_balloon_pops_with_an_intact_substitute --> <!-- observed AIR_BALLOON, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| A substitute stays in place after the hit. | Both Speed values stay the same. Mew loses no HP. The two Berries stay with their holders. |
| Night Shade or Seismic Toss hits the holder directly. | Rattled or the applicable Berry activates. |
| Seismic Toss breaks the substitute in front of Eevee. | The Air Balloon pops. |
| Earthquake misses the target with the Air Balloon. | The Air Balloon stays in place. |

## Pressure and the entire field

**Cause.** The sequences for [Haze and Trick Room](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1060-L1086), [three field moves](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1601-L1620), and [two weather moves](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1891-L1904) omit `hastarget`. This command [checks Pressure](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1113-L1152).

**Possible correction.** Call `hastarget` once for each of the seven moves. Keep the usual cost for a move that targets only the user.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the seven move sequences used `hastarget` after `doturn`. All 58 Pressure checks passed. The seven moves used 2 PP against Pressure and 1 PP without it.

[Pressure](https://bulbapedia.bulbagarden.net/wiki/Pressure_(Ability)#Effect) increases the cost of a move that targets the entire field.
The [tests](../tests/battles/locks/pressure.rs) use Eevee against Mewtwo.
Each move has two PP Ups.
The table gives the PP after one use.
The [game description](https://www.polisheddex.app/abilities/pressure) does not specify an exception for these moves.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Rain Dance from 7 PP | 5 PP | 6 PP | [1df8af2c][game-1df8af2c] <!-- test locks::pressure::rain_dance_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Sunny Day from 7 PP | 5 PP | 6 PP | [1df8af2c][game-1df8af2c] <!-- test locks::pressure::sunny_day_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Hail from 14 PP | 12 PP | 13 PP | [1df8af2c][game-1df8af2c] <!-- test locks::pressure::hail_costs_two_pp_against_pressure --> <!-- observed 13, expected 12 --> |
| Sandstorm from 14 PP | 12 PP | 13 PP | [1df8af2c][game-1df8af2c] <!-- test locks::pressure::sandstorm_costs_two_pp_against_pressure --> <!-- observed 13, expected 12 --> |
| Trick Room from 7 PP | 5 PP | 6 PP | [1df8af2c][game-1df8af2c] <!-- test locks::pressure::trick_room_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Haze from 42 PP | 40 PP | 41 PP | [1df8af2c][game-1df8af2c] <!-- test locks::pressure::haze_costs_two_pp_against_pressure --> <!-- observed 41, expected 40 --> |
| Perish Song from 7 PP | 5 PP | 6 PP | [1df8af2c][game-1df8af2c] <!-- test locks::pressure::perish_song_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The same seven moves against Insomnia | Each costs 1 PP. |
| Spikes, Toxic Spikes, and Growl against Pressure | Each costs 2 PP. |
| Aqua Tail misses or hits Protect against Pressure. | Aqua Tail costs 2 PP. |
| Swords Dance, Reflect, and Recover against Pressure | Each costs 1 PP. |
| Tackle starts with 1 PP against Pressure. | Tackle hits. The PP count stops at 0. |

## A switch changes the other side

**Cause.** The [reset routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) writes zero to two consecutive bytes after the first byte. Both writes advance HL. The routine processes five bytes in a [four-byte record](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/ram/wram0.asm#L312-L372). When the opponent switches, the fifth write applies the mask `$94` to `wPlayerAbility`. When the player switches, the same write clears the Flash Fire bit in `wEnemySubStatus1`.

**Possible correction.** Remove `xor a` and `ld [hli], a` on [lines 3030 and 3031](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3030-L3031). Keep the reset for the second byte. The [opponent's switch](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3049-L3053) and the [player's switch](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3101-L3105) use the same routine as Baton Pass.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], I removed only the two extra instructions. All six checks below passed. The active member on the other side kept its ability or its Flash Fire bonus.

In the [switch tests](../tests/battles/switches/other_side.rs), Koffing or Flareon stays in slot 1. Only the other trainer replaces Eevee with Onix. The tests read the ability separately from the result of Earthquake.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Koffing. Eevee switches. Onix uses Earthquake. | Koffing keeps 115 HP. | Koffing has 92 HP. | [1df8af2c][game-1df8af2c] <!-- test switches::other_side::avoids_earthquake_when_the_foe_switches::player --> <!-- observed 92, expected 115 --> |
| Player Koffing. Eevee uses Baton Pass. Onix uses Earthquake. | Koffing keeps 115 HP. | Koffing has 92 HP. | [1df8af2c][game-1df8af2c] <!-- test switches::other_side::avoids_earthquake_when_the_foe_uses_baton_pass::player --> <!-- observed 92, expected 115 --> |
| Opponent Flareon. Eevee switches. | Flash Fire stays active. | The bonus flag clears. | [1df8af2c][game-1df8af2c] <!-- test switches::other_side::keeps_flash_fire_bonus_when_the_foe_switches::opponent --> <!-- observed assertion failed: b.state().active(side).flash_fire_active() --> |
| Opponent Flareon. Eevee uses Baton Pass. | Flash Fire stays active. | The bonus flag clears. | [1df8af2c][game-1df8af2c] <!-- test switches::other_side::keeps_flash_fire_bonus_when_the_foe_uses_baton_pass::opponent --> <!-- observed assertion failed: b.state().active(side).flash_fire_active() --> |
| Player Koffing. Eevee switches. | Koffing keeps Levitate. | Koffing has Suction Cups. | [1df8af2c][game-1df8af2c] <!-- test switches::other_side::keeps_levitate_when_the_foe_switches::player --> <!-- observed SUCTION_CUPS, expected LEVITATE --> |
| Player Koffing. Eevee uses Baton Pass. | Koffing keeps Levitate. | Koffing has Suction Cups. | [1df8af2c][game-1df8af2c] <!-- test switches::other_side::keeps_levitate_when_the_foe_uses_baton_pass::player --> <!-- observed SUCTION_CUPS, expected LEVITATE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Eevee uses Splash. Both sides. | Koffing keeps Levitate. Earthquake does no damage. Flareon keeps the bonus. |
| Koffing has Stench. Eevee switches or uses Baton Pass. | Earthquake removes HP. |
| The player replaces Eevee. Koffing belongs to the opponent. | Koffing keeps Levitate and all its HP. |

## Baton Pass and the transferred effects

**Cause.** The [extra write](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) clears the third byte. The confusion mask then applies to the fourth byte. It removes Focus Energy and Substitute. The [record layout](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/ram/wram0.asm#L334-L356) puts confusion in byte 3 and the other two effects in byte 4.

**Possible correction.** Apply the [switch correction](#a-switch-changes-the-other-side). Use the confusion mask on byte 3 and the last mask on byte 4.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the reset stopped after four bytes. All seven checks below passed.

The [transfer tests](../tests/battles/switches/transfer.rs) use the same team with an ordinary switch. The [move test](../tests/battles/moves/baton_pass.rs) also checks an undamaged substitute.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Scyther passes an intact substitute. | Eevee has a substitute. | Eevee has no substitute. | [1df8af2c][game-1df8af2c] <!-- test moves::baton_pass::transfers_a_substitute --> <!-- observed assertion failed: b.player().behind_substitute() --> |
| Opponent. Mew passes a damaged substitute. | Seismic Toss hits the substitute. | Seismic Toss hits Magikarp. | [1df8af2c][game-1df8af2c] <!-- test switches::transfer::opponent_a_damaged_substitute_keeps_its_hp --> <!-- observed false, expected true --> |
| Opponent. Mew passes Focus Energy. | Focus Energy stays active for Magikarp. | Focus Energy ends. | [1df8af2c][game-1df8af2c] <!-- test switches::transfer::opponent_baton_pass_keeps_focus_energy --> <!-- observed false, expected true --> |
| Opponent. Mew passes confusion. | Smeargle is confused. | Smeargle has no confusion. | [1df8af2c][game-1df8af2c] <!-- test switches::transfer::opponent_baton_pass_keeps_remaining_confusion --> <!-- observed false, expected true --> |
| Player. Mew passes a damaged substitute. | Seismic Toss hits the substitute. | Seismic Toss hits Magikarp. | [1df8af2c][game-1df8af2c] <!-- test switches::transfer::player_a_damaged_substitute_keeps_its_hp --> <!-- observed false, expected true --> |
| Player. Mew passes Focus Energy. | Focus Energy stays active for Magikarp. | Focus Energy ends. | [1df8af2c][game-1df8af2c] <!-- test switches::transfer::player_baton_pass_keeps_focus_energy --> <!-- observed false, expected true --> |
| Player. Mew passes confusion. | Smeargle is confused. | Smeargle has no confusion. | [1df8af2c][game-1df8af2c] <!-- test switches::transfer::player_baton_pass_keeps_remaining_confusion --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use an ordinary switch. | The reserve has no substitute, confusion, or Focus Energy. |
| Use Baton Pass with Curse or Leech Seed. | The reserve takes the applicable damage. |

## Abilities after a replacement

**Cause.** The [opponent's entry routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3011-L3015) reaches the [extra write](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043). It changes the player's ability before the game can apply it. In both weather tests, only the opponent's ability appears in the messages.

**Possible correction.** Apply the [switch correction](#a-switch-changes-the-other-side). Keep the existing order for entry abilities.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the reset stopped after four bytes. Both weather tests, both Intimidate tests, and the Bad Dreams test passed.

The [double knockout tests](../tests/battles/faints/replacement.rs) use Explosion. The [switch offer](../tests/battles/switches/style.rs) and [Bad Dreams](../tests/battles/status/bad_dreams.rs) tests use separate teams.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Fast opponent Vulpix. Slow player Politoed. | Drizzle sets rain last. | Sunlight remains. | [1df8af2c][game-1df8af2c] <!-- test faints::replacement::a_fast_opponent_sets_sun_first --> <!-- observed Sun, expected Rain --> |
| Fast opponent Politoed. Slow player Vulpix. | Drought sets sunlight last. | Rain remains. | [1df8af2c][game-1df8af2c] <!-- test faints::replacement::a_slow_player_sets_sun_last --> <!-- observed Rain, expected Sun --> |
| The player sends out Gyarados after Explosion. | Magikarp has Attack stage −1. | Magikarp has Attack stage 0. | [1df8af2c][game-1df8af2c] <!-- test faints::replacement::the_player_intimidates_the_new_target --> <!-- observed 0, expected -1 --> |
| Opponent Eevee enters asleep against Drowzee. | Eevee has 114 HP. | Eevee keeps 130 HP. | [1df8af2c][game-1df8af2c] <!-- test status::bad_dreams::a_sleeping_replacement_loses_hp::opponent --> <!-- observed 130, expected 114 --> |
| The player accepts the switch and sends out Arbok. | Snorlax has Attack stage −1. | Snorlax has Attack stage 0. | [1df8af2c][game-1df8af2c] <!-- test switches::style::an_entry_ability_applies_to_the_replacement --> <!-- observed 0, expected -1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The opponent sends out Gyarados with Intimidate. | The player's Attack stage decreases to −1. |
| Gyarados has Moxie in place of Intimidate. | The Attack stage stays at 0. |
| The player's sleeping Eevee enters against Bad Dreams. | Eevee loses 16 HP. |

## Weather and Speed after a switch

**Cause.** The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) changes the ability of the player's active member when the opponent replaces a member. The weather continues. The original Speed ability no longer applies.

**Possible correction.** Apply the [switch correction](#a-switch-changes-the-other-side). Keep the weather and Cloud Nine checks.

**Local check.** I used a copy of [3298be93][game-3298be93]. All 200 checks in the weather comparison passed.

In the [Speed tests](../tests/battles/weather/cloud_nine.rs), the first turn verifies the increase before Golduck enters. Damp must permit this increase. Cloud Nine must stop it only while Golduck is active.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Bulbasaur. Chlorophyll in sun. Cloud Nine leaves. | Speed 130. | Speed 65. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_cloud_nine_stops_chlorophyll_until_golduck_leaves --> <!-- observed 65, expected 130 --> |
| Sandshrew. Sand Rush in sand. Cloud Nine leaves. | Speed 120. | Speed 60. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_cloud_nine_stops_sand_rush_until_golduck_leaves --> <!-- observed 60, expected 120 --> |
| Alolan Sandshrew. Slush Rush in hail. Cloud Nine leaves. | Speed 120. | Speed 60. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_cloud_nine_stops_slush_rush_until_golduck_leaves --> <!-- observed 60, expected 120 --> |
| Horsea. Swift Swim in rain. Cloud Nine leaves. | Speed 160. | Speed 80. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_cloud_nine_stops_swift_swim_until_golduck_leaves --> <!-- observed 80, expected 160 --> |
| Bulbasaur. Chlorophyll in sun. Damp enters. | Speed 130. | Speed 65. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_damp_keeps_chlorophyll_active --> <!-- observed 65, expected 130 --> |
| Sandshrew. Sand Rush in sand. Damp enters. | Speed 120. | Speed 60. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_damp_keeps_sand_rush_active --> <!-- observed 60, expected 120 --> |
| Alolan Sandshrew. Slush Rush in hail. Damp enters. | Speed 120. | Speed 60. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_damp_keeps_slush_rush_active --> <!-- observed 60, expected 120 --> |
| Horsea. Swift Swim in rain. Damp enters. | Speed 160. | Speed 80. | [1df8af2c][game-1df8af2c] <!-- test weather::cloud_nine::player_damp_keeps_swift_swim_active --> <!-- observed 80, expected 160 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The opponent has the Speed ability. Golduck enters with Damp. | Speed stays at twice the base value. |
| The opponent has the Speed ability. Golduck leaves with Cloud Nine. | Speed returns to twice the base value. |

## Ability and bonus before Transform

**Cause.** The [extra write](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) changes the player's ability or the opponent's Flash Fire flag. In the Fly tests, the ability check fails before Mew can use Transform.

**Possible correction.** Apply the [switch correction](#a-switch-changes-the-other-side). Check [Transform during Fly](#transform-and-target-selection) and [Flash Fire after a change of ability](#flash-fire-after-a-change-of-ability) separately.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the reset stopped after four bytes. All four checks passed. Mew kept No Guard and copied Crobat during Fly. The opponent kept the Flash Fire bonus.

The [Fly tests](../tests/battles/copying/transform.rs) use Skill Swap before Crobat enters. The [Flash Fire tests](../tests/battles/copying/flash_fire.rs) use two Flareon with Flash Fire.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Opponent Mew copies Flash Fire after activation. Use Ember. | Ember does 30 HP of damage. | Ember does 21 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::flash_fire::ember_keeps_the_bonus_with_flash_fire::opponent --> <!-- observed 21, expected 30 --> |
| Opponent Mew copies the second Flareon after Ember activates Flash Fire. | The Flash Fire flag stays set. | The flag is clear. | [1df8af2c][game-1df8af2c] <!-- test copying::flash_fire::the_users_flash_fire_state_survives_transform::opponent --> <!-- observed false, expected true --> |
| Player Mew takes Guts. Crobat enters. | Mew keeps Guts. | Mew has Suction Cups before Fly. | [1df8af2c][game-1df8af2c] <!-- test copying::transform::guts_does_not_allow_a_copy_during_fly::player --> <!-- observed SUCTION_CUPS, expected GUTS --> |
| Player Mew takes No Guard. Crobat enters. | Mew keeps No Guard. | Mew has Suction Cups before Fly. | [1df8af2c][game-1df8af2c] <!-- test copying::transform::player_no_guard_allows_a_copy_during_fly --> <!-- observed SUCTION_CUPS, expected NO_GUARD --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The opponent's Mew takes Guts. Crobat enters. | Mew keeps Guts. Transform fails during Fly. |
| The player's Mew copies a second Flareon with Flash Fire after activation. | The flag stays set. Ember does 30 HP of damage. |

## Eject Button after a switch move

**Cause.** The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5687-L5701) stores the request from U-turn or Volt Switch. It rejects the later request from the Eject Button.

**Rule to confirm.** Give the holder its switch. For generation VII, cancel the attacker's switch. Confirm which generation applies to the attacker.

In the [tests](../tests/battles/switches/precedence.rs), Octillery hits Snorlax with a switch move.
Snorlax survives.
Both teams have one reserve.
The [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect) must activate and replace Snorlax.
The tests use the [Generation VII item rules](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L752) for Octillery.
Confirm the intended rule for the attacker.

Generation IX permits both members to switch.
The holder must switch under either rule.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses U-turn. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_eject_button_is_consumed_after_u_turn --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Player uses U-turn. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_eject_button_replaces_the_target_after_u_turn --> <!-- observed 1, expected 2 --> |
| Player uses U-turn. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_eject_button_keeps_the_u_turn_user_in_battle --> <!-- observed 2, expected 1 --> |
| Player uses Volt Switch. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_eject_button_is_consumed_after_volt_switch --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Player uses Volt Switch. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_eject_button_replaces_the_target_after_volt_switch --> <!-- observed 1, expected 2 --> |
| Player uses Volt Switch. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_eject_button_keeps_the_volt_switch_user_in_battle --> <!-- observed 2, expected 1 --> |
| Opponent uses U-turn. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_eject_button_is_consumed_after_u_turn --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Opponent uses U-turn. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_eject_button_replaces_the_target_after_u_turn --> <!-- observed 1, expected 2 --> |
| Opponent uses U-turn. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_eject_button_keeps_the_u_turn_user_in_battle --> <!-- observed 2, expected 1 --> |
| Opponent uses Volt Switch. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_eject_button_is_consumed_after_volt_switch --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Opponent uses Volt Switch. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_eject_button_replaces_the_target_after_volt_switch --> <!-- observed 1, expected 2 --> |
| Opponent uses Volt Switch. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_eject_button_keeps_the_volt_switch_user_in_battle --> <!-- observed 2, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery uses Tackle. | Slot 2 replaces Snorlax. |
| U-turn or Volt Switch misses. | Both members stay in battle. Snorlax keeps the item. |
| Snorlax has no item. | Slot 2 replaces Octillery. Snorlax stays in battle. |

## Red Card after a switch move

**Cause.** The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5687-L5701) keeps the request from the move. This prevents the Red Card from requesting a forced switch.

**Possible correction.** Give the Red Card priority over the move. Consume the card and show its message when the card forces the switch.

The [tests](../tests/battles/switches/precedence.rs) give Octillery one reserve.
Octillery leaves the battle under both rules.
The [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) must force that switch.
The tests check the item and the message separately.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses U-turn. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_red_card_is_consumed_after_u_turn --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Player uses U-turn. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_red_card_announces_the_forced_switch_after_u_turn --> <!-- observed false, expected true --> |
| Player uses Volt Switch. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_red_card_is_consumed_after_volt_switch --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Player uses Volt Switch. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_red_card_announces_the_forced_switch_after_volt_switch --> <!-- observed false, expected true --> |
| Opponent uses U-turn. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_red_card_is_consumed_after_u_turn --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Opponent uses U-turn. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_red_card_announces_the_forced_switch_after_u_turn --> <!-- observed false, expected true --> |
| Opponent uses Volt Switch. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_red_card_is_consumed_after_volt_switch --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Opponent uses Volt Switch. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_red_card_announces_the_forced_switch_after_volt_switch --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery uses Tackle. | The game announces the forced switch. |
| U-turn or Volt Switch misses. | Snorlax keeps the Red Card. |
| Snorlax has no item. | Octillery switches without a forced switch message. |

## Suction Cups and the Eject Button

**Cause.** The [Suction Cups check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L869-L890) runs for both items of the target. It stops the Eject Button even though only its holder must leave.

**Possible correction.** Check Suction Cups only when the item forces the attacker to leave.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the game checked the attacker's Suction Cups only for a forced switch. The Eject Button worked on both sides. Suction Cups still stopped the Red Card on both sides.

In the [tests](../tests/battles/switches/precedence.rs), Octillery uses Tackle.
Snorlax has an [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect).
The game uses the item in both failed checks.
[Suction Cups](https://bulbapedia.bulbagarden.net/wiki/Suction_Cups_(Ability)#Effect) protects Octillery from a forced switch.
It must not prevent Snorlax from leaving.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player attacks with Suction Cups. | Slot 2 replaces Snorlax. | Snorlax stays in slot 1. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_the_attackers_suction_cups_cannot_block_eject_button --> <!-- observed 1, expected 2 --> |
| Opponent attacks with Suction Cups. | Slot 2 replaces Snorlax. | Snorlax stays in slot 1. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_the_attackers_suction_cups_cannot_block_eject_button --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery has Sniper. | Slot 2 replaces Snorlax. |
| Octillery has Suction Cups. Snorlax has a Red Card. | Snorlax uses the card. Octillery stays in battle. |

## Red Card before recoil and recovery

**Cause.** The [end of move routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3753-L3756) processes the attacker's Life Orb or Shell Bell before the Red Card.

**Possible correction.** Check the Red Card first. Skip the attacker's item effect if the Red Card forces the attacker to leave.

Octillery starts with 75 HP in the [tests](../tests/battles/switches/precedence.rs).
Octillery uses Tackle on Snorlax.
The [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) must remove Octillery before its item changes its HP.
The tests read the HP of Octillery on the bench.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player holds a Life Orb. | Octillery keeps 75 HP. | Octillery has 60 HP. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_red_card_prevents_life_orb_damage --> <!-- observed 60, expected 75 --> |
| Player holds a Shell Bell. | Octillery keeps 75 HP. | Octillery has 78 HP. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::player_red_card_prevents_shell_bell_recovery --> <!-- observed 78, expected 75 --> |
| Opponent holds a Life Orb. | Octillery keeps 75 HP. | Octillery has 60 HP. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_red_card_prevents_life_orb_damage --> <!-- observed 60, expected 75 --> |
| Opponent holds a Shell Bell. | Octillery keeps 75 HP. | Octillery has 78 HP. | [1df8af2c][game-1df8af2c] <!-- test switches::precedence::opponent_red_card_prevents_shell_bell_recovery --> <!-- observed 78, expected 75 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use a Life Orb without a Red Card. | Octillery has 60 HP. |
| Use a Shell Bell without a Red Card. | Octillery has 78 HP. |

## Eject Pack after an Attack boost

**Cause.** The [Eject Pack check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3602-L3631) looks for a stage below 0. A decrease to 0 or +1 does not pass this check.

**Possible correction.** Record whether a stat decreased during the action. Use that result for the Eject Pack.

In the [tests](../tests/battles/switches/pack.rs), Mew holds an Eject Pack.
Snorlax uses Growl after Mew increases its Attack.
The [Eject Pack](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L1712-L1727) must respond to the decrease.
The tests check the active party slot.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses Growth. Attack falls from +1 to 0. | Slot 2 replaces Mew. | Mew stays in slot 1. | [1df8af2c][game-1df8af2c] <!-- test switches::pack::player_eject_pack_activates_from_plus_one_to_zero --> <!-- observed 1, expected 2 --> |
| Player uses Swords Dance. Attack falls from +2 to +1. | Slot 2 replaces Mew. | Mew stays in slot 1. | [1df8af2c][game-1df8af2c] <!-- test switches::pack::player_eject_pack_activates_from_plus_two_to_plus_one --> <!-- observed 1, expected 2 --> |
| Opponent uses Growth. Attack falls from +1 to 0. | Slot 2 replaces Mew. | Mew stays in slot 1. | [1df8af2c][game-1df8af2c] <!-- test switches::pack::opponent_eject_pack_activates_from_plus_one_to_zero --> <!-- observed 1, expected 2 --> |
| Opponent uses Swords Dance. Attack falls from +2 to +1. | Slot 2 replaces Mew. | Mew stays in slot 1. | [1df8af2c][game-1df8af2c] <!-- test switches::pack::opponent_eject_pack_activates_from_plus_two_to_plus_one --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Growl reduces Attack from 0 to −1. | Slot 2 replaces Mew. The pack is gone. |
| Contrary reverses the decrease. | The holder stays in battle and keeps the pack. |
| Use White Herb with Growth or Swords Dance. | Mew keeps the herb. The final stage is 0 or +1. |
| Use White Herb without an Attack boost. | The herb restores Attack to 0. Mew stays in battle. |

## Solar Beam in adverse weather

**Cause.** The [move sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L2011-L2015) loads power 120 into [register D](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3954-L3964) before the weather check. The [new command](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1230-L1247) halves the stored power. The [damage calculation](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4309-L4328) still uses 120 from D.

**Possible correction.** Use `srl d` in the penalty branch. Keep the exceptions for clear weather, sunlight, and Mega Sol.

**Local check.** I used a copy of [3298be93][game-3298be93]. With this change, all 198 checks for Solar Beam, weather damage, and Mega Sol passed.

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
| Player in rain, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::player_solar_beam_in_rain --> <!-- observed 54, expected 28 --> |
| Player in rain, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_rain --> <!-- observed 54, expected 28 --> |
| Player in a sandstorm, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::player_solar_beam_in_sand --> <!-- observed 54, expected 28 --> |
| Player in a sandstorm, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_sand --> <!-- observed 54, expected 28 --> |
| Player in hail, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::player_solar_beam_in_hail --> <!-- observed 54, expected 28 --> |
| Player in hail, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_hail --> <!-- observed 54, expected 28 --> |
| Opponent in rain, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::opponent_solar_beam_in_rain --> <!-- observed 54, expected 28 --> |
| Opponent in rain, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_rain --> <!-- observed 54, expected 28 --> |
| Opponent in a sandstorm, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::opponent_solar_beam_in_sand --> <!-- observed 54, expected 28 --> |
| Opponent in a sandstorm, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_sand --> <!-- observed 54, expected 28 --> |
| Opponent in hail, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::opponent_solar_beam_in_hail --> <!-- observed 54, expected 28 --> |
| Opponent in hail, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [1df8af2c][game-1df8af2c] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_hail --> <!-- observed 54, expected 28 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clear weather without an item. | Raichu charges for one turn. Mew loses 54 HP on the next turn. |
| Clear weather with a Power Herb. | Raichu uses the item. Mew loses 54 HP on the first turn of the move. |
| Sun with or without a Power Herb. | Raichu attacks immediately. Mew loses 54 HP. Raichu keeps the item if present. |
| Rain, sand, or hail. | Raichu charges without the item. A Power Herb permits an immediate attack and disappears. |

## Survival after confusion damage

**Cause.** The [confusion routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L733-L752) calls [a routine that skips items](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4744-L4758). It also skips the [survival checks](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2725-L2752) for a direct hit.

**Possible correction.** Check Sturdy and Focus Sash at full HP. Check Focus Band at any HP. Apply these checks before a lethal hit from confusion.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the confusion routine used the same survival checks as a direct hit. All 20 survival tests on that build passed. That version used rolls 29 and 30 for Focus Band. The current tests use 9 and 10.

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
| Player. Sturdy at full HP. | Geodude survives with 1 HP. | Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::player_sturdy_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Player. Focus Sash at full HP. | Geodude uses the item and survives with 1 HP. | Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::player_focus_sash_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Player. Focus Band at 20 HP. Roll 9. | The game uses 9. Geodude survives with 1 HP. | The game skips the check. Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::player_focus_band_stops_confusion_on_9 --> <!-- observed [], expected [(100, 9)] --> |
| Player. Focus Band at 20 HP. Roll 10. | The game uses 10. Geodude faints. | The game skips the check. Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::player_focus_band_checks_confusion_and_fails_on_10 --> <!-- observed [], expected [(100, 10)] --> |
| Opponent. Sturdy at full HP. | Geodude survives with 1 HP. | Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::opponent_sturdy_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Opponent. Focus Sash at full HP. | Geodude uses the item and survives with 1 HP. | Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::opponent_focus_sash_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Opponent. Focus Band at 20 HP. Roll 9. | The game uses 9. Geodude survives with 1 HP. | The game skips the check. Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::opponent_focus_band_stops_confusion_on_9 --> <!-- observed [], expected [(100, 9)] --> |
| Opponent. Focus Band at 20 HP. Roll 10. | The game uses 10. Geodude faints. | The game skips the check. Geodude faints. | [1df8af2c][game-1df8af2c] <!-- test status::survival::opponent_focus_band_checks_confusion_and_fails_on_10 --> <!-- observed [], expected [(100, 10)] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Full HP with Rock Head and no item. | Geodude faints. |
| 20 HP with Sturdy or Focus Sash. | Geodude faints. |
| Full HP with Focus Sash. Geodude uses Splash. | Geodude keeps 115 HP and the item. |
| 20 HP with Focus Band. Dragon Rage hits. | The game uses the specified roll. Geodude survives on 9 and faints on 10. |

## Synchronize and the random check

**Cause.** [Synchronize](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L814-L827) goes to the [random check for contact abilities](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L851-L876). This check rejects the values 3 to 9. Synchronize must return each applicable status without this check.

**Possible correction.** Use a separate path to the status check for Synchronize. Keep the random check for Static, Flame Body, and Poison Point. Keep the checks for immunity.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], Synchronize skipped the random check. It set B to 1 before the status check. All 100 [status tests](../tests/battles/status/synchronize.rs), 56 [contact tests](../tests/battles/status/contact.rs), and both [direct Toxic tests](../tests/battles/hazards/synchronize.rs) passed.

The [roll tests](../tests/battles/status/synchronize/rolls.rs) change only the supplied value from 2 to 3. The other checks use the usual sequence for the return of the status.
A change in this sequence can change individual results. It cannot explain the difference between the two fixed rolls.
Of the checks in this group and the [substitute group](#synchronize-through-a-substitute), six started to fail and two started to pass after [b9f0bc5b][game-b9f0bc5b].
The eight checks on roll 3 still fail. For each of the same cases, roll 2 returns the status.
The [Synchronize article](https://wiki.pokemonwiki.com/wiki/シンクロ), revision 718809, lists the status conditions. These checks do not require a specific order for unrelated move effects.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Abra. Glare. | Eevee gets paralysis. | Eevee stays healthy. | [1df8af2c][game-1df8af2c] <!-- test abilities::synchronize::returns_paralysis_to_the_attacker --> <!-- observed Healthy, expected Paralysis --> |
| Opponent Machop. No Safeguard. Toxic. | Machop gets bad poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::opponent_synchronize_returns_toxic --> <!-- observed Healthy, expected Toxic --> |
| Opponent Machop. No Safeguard. Will-O-Wisp. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::opponent_synchronize_returns_will_o_wisp --> <!-- observed Healthy, expected Burn --> |
| Player Machop. No Safeguard. Toxic. | Machop gets bad poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::player_synchronize_returns_toxic --> <!-- observed Healthy, expected Toxic --> |
| Player Machop. No Safeguard. Will-O-Wisp. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test screens::indirect::player_synchronize_returns_will_o_wisp --> <!-- observed Healthy, expected Burn --> |
| Opponent Abra. Will-O-Wisp. Abra holds a Lum Berry. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_burn_before_lum_berry --> <!-- observed Healthy, expected Burn --> |
| Opponent Abra. Glare. Abra holds a Lum Berry. | Machop gets paralysis. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_paralysis_before_lum_berry --> <!-- observed Healthy, expected Paralysis --> |
| Opponent Abra. PoisonPowder. Abra holds a Lum Berry. | Machop gets poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_poison_before_lum_berry --> <!-- observed Healthy, expected Poison --> |
| Opponent Abra. Poison Point gives Abra poison. | Seadra gets poison. | Seadra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_poison_to_seadra --> <!-- observed Healthy, expected Poison --> |
| Opponent Abra. Poison Jab. | Machop gets poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_the_effect_of_poison_jab --> <!-- observed Healthy, expected Poison --> |
| Opponent Abra. Thunderbolt. | Machop gets paralysis. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_the_effect_of_thunderbolt --> <!-- observed Healthy, expected Paralysis --> |
| Player Abra. Glare. Abra holds a Lum Berry. | Machop gets paralysis. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_paralysis_before_lum_berry --> <!-- observed Healthy, expected Paralysis --> |
| Player Abra. Poison Point gives Abra poison. | Seadra gets poison. | Seadra stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_poison_to_seadra --> <!-- observed Healthy, expected Poison --> |
| Player Abra. Ember. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_the_effect_of_ember --> <!-- observed Healthy, expected Burn --> |
| Opponent Abra. Toxic. Abra holds a Lum Berry. | Machop gets bad poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_bad_poison_before_lum_berry --> <!-- observed Healthy, expected Toxic --> |
| Player Abra. Will-O-Wisp. Abra holds a Lum Berry. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_burn_before_lum_berry --> <!-- observed Healthy, expected Burn --> |
| Player Abra. PoisonPowder. Abra holds a Lum Berry. | Machop gets poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_poison_before_lum_berry --> <!-- observed Healthy, expected Poison --> |
| Player Abra. Thunderbolt. | Machop gets paralysis. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_the_effect_of_thunderbolt --> <!-- observed Healthy, expected Paralysis --> |
| Direct hit without Toxic Spikes. Player Machop uses Toxic on Abra. | Machop gets bad poison. | Abra gets bad poison. Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test hazards::synchronize::a_direct_toxic_returns_bad_poison_to_the_user --> <!-- observed Healthy, expected Toxic --> |
| Opponent Abra. Will-O-Wisp. Roll 3. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_burn_on_roll_3::opponent --> <!-- observed Healthy, expected Burn --> |
| Player Abra. Will-O-Wisp. Roll 3. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_burn_on_roll_3::player --> <!-- observed Healthy, expected Burn --> |
| Opponent Abra. Glare. Roll 3. | Machop gets paralysis. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_paralysis_on_roll_3::opponent --> <!-- observed Healthy, expected Paralysis --> |
| Player Abra. Glare. Roll 3. | Machop gets paralysis. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_paralysis_on_roll_3::player --> <!-- observed Healthy, expected Paralysis --> |
| Opponent Abra. PoisonPowder. Roll 3. | Machop gets poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_poison_on_roll_3::opponent --> <!-- observed Healthy, expected Poison --> |
| Player Abra. PoisonPowder. Roll 3. | Machop gets poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_poison_on_roll_3::player --> <!-- observed Healthy, expected Poison --> |
| Opponent Abra. Toxic. Roll 3. | Machop gets bad poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_toxic_on_roll_3::opponent --> <!-- observed Healthy, expected Toxic --> |
| Player Abra. Toxic. Roll 3. | Machop gets bad poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_toxic_on_roll_3::player --> <!-- observed Healthy, expected Toxic --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Player Abra holds a Lum Berry. Machop uses Toxic. Use the usual sequence. | Bad poison returns to Machop. The Berry cures Abra. |
| The player uses Glare or PoisonPowder without Safeguard. Use the usual sequence. | The status returns to Machop. |
| Abra has Synchronize. Roll 2. Both sides. | Burn, paralysis, poison, and bad poison return to Machop. |
| Abra has Magic Guard. Roll 2. Both sides. | Machop stays healthy. |
| Machop has Safeguard. | Machop stays healthy. |
| Nidorino gives Abra poison with Poison Point. | Nidorino stays healthy. |

## Synchronize before the Lum Berry message

**Cause.** The [random check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L871-L876) stops Synchronize before it can give Machop paralysis. Abra still uses the Lum Berry.

**Possible correction.** Apply the [Synchronize correction](#synchronize-and-the-random-check) before the game checks the Berries. Keep the existing message order.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the [Synchronize change](#synchronize-and-the-random-check) gave the correct order in both tests. All six message tests passed with the original Berry and text routines.

In the [message tests](../tests/battles/messages/synchronize.rs), the opponent's Machop uses Glare on the player's Abra.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Machop has no item. | The game shows Synchronize before the Lum Berry message. | The game omits the Synchronize message. | [1df8af2c][game-1df8af2c] <!-- test messages::synchronize::synchronize_returns_paralysis_before_the_lum_message::player --> <!-- observed expected ["Abra is paralyzed", "Abra's Synchronize", "Machop is paralyzed", "Lum Berry"] in order, missing "Abra's Synchronize" in [ --> |
| Machop holds a Cheri Berry. | Machop uses its Cheri Berry before Abra uses its Lum Berry. | Machop keeps its Cheri Berry. Abra uses its Lum Berry. | [1df8af2c][game-1df8af2c] <!-- test messages::synchronize::the_attacker_uses_cheri_before_the_target_uses_lum::player --> <!-- observed CHERI_BERRY, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The opponent has Abra with Synchronize. | The game shows the Synchronize message before the Lum Berry message. Machop uses its Cheri Berry first if it has one. |
| Abra has Magic Guard. | The game shows only the Lum Berry message for the Berries. Machop keeps its Cheri Berry. |

## Flinching and the target item

**Cause.** The [flinch routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3459-L3489) keeps the chance in C. The [item check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6573-L6616) replaces C with the target's item parameter. It returns the effect in B. The code compares A with `HELD_COVERT_CLOAK`. The [parameters](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L308-L337) are 0 for Shell Bell and 50 for Eviolite.

**Possible correction.** Save BC before the item check. Copy B to A, restore BC, then compare A with `HELD_COVERT_CLOAK`. Use the original chance for the roll.

**Local check.** I used a copy of [3298be93][game-3298be93]. All 156 flinch tests passed. This includes the Covert Cloak tests.

In the [item tests](../tests/battles/status/flinch/target_item.rs), Tackle hits Eevee. The side in each row owns Eevee.
The normal chance is 10 in 100. Serene Grace doubles this chance. The [King's Rock article](https://wiki.pokemonwiki.com/wiki/おうじゃのしるし), revision 675606, gives the rule.
The [Covert Cloak parameter](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L372-L373) is also zero. A pass with this item alone cannot verify the comparison.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Opponent. King's Rock. Eviolite. Roll 10. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::kings_rock_fails_against_eviolite_on_10::opponent --> <!-- observed true, expected false --> |
| Player. King's Rock. Eviolite. Roll 10. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::kings_rock_fails_against_eviolite_on_10::player --> <!-- observed true, expected false --> |
| Opponent. King's Rock. Shell Bell. Roll 9. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::kings_rock_works_against_shell_bell_on_9::opponent --> <!-- observed false, expected true --> |
| Player. King's Rock. Shell Bell. Roll 9. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::kings_rock_works_against_shell_bell_on_9::player --> <!-- observed false, expected true --> |
| Opponent. Razor Fang. Eviolite. Roll 10. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::razor_fang_fails_against_eviolite_on_10::opponent --> <!-- observed true, expected false --> |
| Player. Razor Fang. Eviolite. Roll 10. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::razor_fang_fails_against_eviolite_on_10::player --> <!-- observed true, expected false --> |
| Opponent. Razor Fang. Shell Bell. Roll 9. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::razor_fang_works_against_shell_bell_on_9::opponent --> <!-- observed false, expected true --> |
| Player. Razor Fang. Shell Bell. Roll 9. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::razor_fang_works_against_shell_bell_on_9::player --> <!-- observed false, expected true --> |
| Opponent. Serene Grace and King's Rock. Eviolite. Roll 20. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::serene_grace_and_kings_rock_fails_against_eviolite_on_20::opponent --> <!-- observed true, expected false --> |
| Player. Serene Grace and King's Rock. Eviolite. Roll 20. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::serene_grace_and_kings_rock_fails_against_eviolite_on_20::player --> <!-- observed true, expected false --> |
| Opponent. Serene Grace and King's Rock. Shell Bell. Roll 19. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::serene_grace_and_kings_rock_works_against_shell_bell_on_19::opponent --> <!-- observed false, expected true --> |
| Player. Serene Grace and King's Rock. Shell Bell. Roll 19. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::serene_grace_and_kings_rock_works_against_shell_bell_on_19::player --> <!-- observed false, expected true --> |
| Opponent. Stench. Eviolite. Roll 10. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::stench_fails_against_eviolite_on_10::opponent --> <!-- observed true, expected false --> |
| Player. Stench. Eviolite. Roll 10. | Eevee does not flinch. | Eevee flinches. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::stench_fails_against_eviolite_on_10::player --> <!-- observed true, expected false --> |
| Opponent. Stench. Shell Bell. Roll 9. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::stench_works_against_shell_bell_on_9::opponent --> <!-- observed false, expected true --> |
| Player. Stench. Shell Bell. Roll 9. | Eevee flinches. | Eevee does not flinch. | [1df8af2c][game-1df8af2c] <!-- test status::flinch::target_item::stench_works_against_shell_bell_on_9::player --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Shell Bell. Roll 10, or 20 with Serene Grace. | Eevee does not flinch. |
| Eviolite. Roll 9, or 19 with Serene Grace. | Eevee flinches. |
| Covert Cloak. King's Rock, Razor Fang, or Stench. | Eevee does not flinch. |

## Synchronize through a substitute

**Cause.** The [Synchronize routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L814-L877) uses the 30% check for contact abilities. For ordinary poison, it also enters `DoPoisonAbility` without setting B to 1. This can leave the [substitute check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4964-L5018) active.

**Possible correction.** Give Synchronize a separate path to the status check. Set B to 1. Keep the type and ability restrictions.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], Synchronize set B to 1 and skipped the random check. All seven checks below passed. Machop stayed healthy when Abra had Magic Guard.

In the [substitute tests](../tests/battles/status/synchronize.rs), Machop makes a substitute before it gives Abra a status.
The first column identifies Abra's side. Abra has [Synchronize](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Effect).
The ability must give Machop the same status. Only the rows with a roll number use a specified value.
The substitute must stay in place.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. PoisonPowder. | Machop gets poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_poison_through_a_substitute --> <!-- observed Healthy, expected Poison --> |
| Opponent. Will-O-Wisp. | Machop gets a burn. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_burn_through_a_substitute --> <!-- observed Healthy, expected Burn --> |
| Opponent. PoisonPowder. | Machop gets poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_poison_through_a_substitute --> <!-- observed Healthy, expected Poison --> |
| Opponent. Toxic. | Machop gets bad poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::opponent_synchronize_returns_bad_poison_through_a_substitute --> <!-- observed Healthy, expected Toxic --> |
| Player. Glare. | Machop gets paralysis. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::player_synchronize_returns_paralysis_through_a_substitute --> <!-- observed Healthy, expected Paralysis --> |
| Opponent Abra. Machop uses PoisonPowder. Roll 2. | Both members have poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_poison_through_substitute_on_roll_2::opponent --> <!-- observed Healthy, expected Poison --> |
| Player Abra. Machop uses PoisonPowder. Roll 2. | Both members have poison. | Machop stays healthy. | [1df8af2c][game-1df8af2c] <!-- test status::synchronize::rolls::returns_poison_through_substitute_on_roll_2::player --> <!-- observed Healthy, expected Poison --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Magic Guard. Machop has a substitute. | Only Abra gets the status. |
| Player Abra. Machop has a substitute. Use the usual sequence. | Burn and bad poison return to Machop. |
| Opponent Abra. Machop has a substitute. Use the usual sequence. | Paralysis returns to Machop. |
| Roll 2. Machop has a substitute. Abra has Synchronize. | Burn, paralysis, and bad poison return on both sides. |

## Crash damage with Magic Guard

**Cause.** The [crash routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2843-L2858) checks the move effect and takes half of maximum HP. It skips the check for Magic Guard.

**Possible correction.** Check the current ability before crash damage. Keep the chance to miss and the penalty for Rock Head.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the crash routine returned before the HP deduction for Magic Guard. All 48 crash tests passed. Rock Head still allowed crash damage.

In the [tests](../tests/battles/health/crash.rs), Clefairy uses Hi Jump Kick at 145 HP.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) prevents crash damage.
[Rock Head](https://bulbapedia.bulbagarden.net/wiki/Rock_Head_(Ability)#Effect) permits crash damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. The accuracy check fails on 90. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [1df8af2c][game-1df8af2c] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_a_miss --> <!-- observed 72, expected 0 --> |
| Player. Mew uses Protect. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [1df8af2c][game-1df8af2c] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_protect --> <!-- observed 72, expected 0 --> |
| Player. Gastly is immune. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [1df8af2c][game-1df8af2c] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_a_ghost --> <!-- observed 72, expected 0 --> |
| Opponent. The accuracy check fails on 90. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [1df8af2c][game-1df8af2c] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_a_miss --> <!-- observed 72, expected 0 --> |
| Opponent. Mew uses Protect. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [1df8af2c][game-1df8af2c] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_protect --> <!-- observed 72, expected 0 --> |
| Opponent. Gastly is immune. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [1df8af2c][game-1df8af2c] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_a_ghost --> <!-- observed 72, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. Hi Jump Kick fails. | Clefairy loses 72 HP. |
| Clefairy has Magic Guard. Hi Jump Kick hits. | Clefairy keeps 145 HP. |
| Aerodactyl has Rock Head. Hi Jump Kick fails. | Aerodactyl loses half of its maximum HP. |

## Belly Drum with Contrary

**Cause.** The [move](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/belly_drum.asm#L1-L16) checks for failure after [Contrary reverses the stat change](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/stats.asm#L49-L57). This reverses the result at the two limits.

**Possible correction.** Check the initial Attack stage first. Stop at +6. At −6 with Contrary, keep the stage and deduct the HP cost.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the routine checked the original Attack stage before the change. It charged the HP cost at −6 with Contrary. All 50 Belly Drum checks passed.

In the [tests](../tests/battles/health/belly_drum.rs), Shuckle has Contrary and 95 HP.
[Belly Drum](https://bulbapedia.bulbagarden.net/wiki/Belly_Drum_(move)#Effect) must fail at +6 Attack, even with Contrary.
At −6 Attack, [Contrary](https://bulbapedia.bulbagarden.net/wiki/Contrary_(Ability)#Effect) keeps Attack at −6.
Shuckle must still pay 47 HP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Attack at −6. | The move succeeds. Shuckle keeps 48 HP. | The move fails. Shuckle keeps 95 HP. | [1df8af2c][game-1df8af2c] <!-- test health::belly_drum::player_contrary_from_minus_6 --> <!-- observed 95, expected 48 --> |
| Player. Attack at +6. | The move fails. Shuckle keeps 95 HP. | The move succeeds. Shuckle keeps 48 HP. | [1df8af2c][game-1df8af2c] <!-- test health::belly_drum::player_contrary_from_plus_6 --> <!-- observed 48, expected 95 --> |
| Opponent. Attack at −6. | The move succeeds. Shuckle keeps 48 HP. | The move fails. Shuckle keeps 95 HP. | [1df8af2c][game-1df8af2c] <!-- test health::belly_drum::opponent_contrary_from_minus_6 --> <!-- observed 95, expected 48 --> |
| Opponent. Attack at +6. | The move fails. Shuckle keeps 95 HP. | The move succeeds. Shuckle keeps 48 HP. | [1df8af2c][game-1df8af2c] <!-- test health::belly_drum::opponent_contrary_from_plus_6 --> <!-- observed 48, expected 95 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Shuckle has Contrary. Attack starts at −5, −1, 0, +1, or +5. | Attack decreases to −6. Shuckle keeps 48 HP. |
| Shuckle has Gluttony. Attack starts at +6. | The move fails. Shuckle keeps 95 HP. |
| Shuckle has Gluttony. Attack starts at −6. | Attack increases to +6. Shuckle keeps 48 HP. |

## Damp on the user of Explosion

**Cause.** The [ability check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L909-L917) and the [Explosion routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/explosion.asm#L1-L4) read only the target's ability. They miss Damp on the user.

**Possible correction.** Check both active abilities before the user loses HP. Keep the checks for ability suppression.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the routine checked the user's ability before the HP loss. All 46 Explosion checks passed. This includes Damp from Skill Swap.

The [tests](../tests/battles/health/explosion.rs) put [Damp](https://pokemondb.net/ability/damp) on the user, the target, or both.
Damp must prevent Explosion on either side of the field.
[Mew](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/mew.asm) can learn Skill Swap and Explosion.
Mew uses Skill Swap on [Golduck](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/golduck.asm) on turn 1 and Explosion on turn 2.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Golduck starts with Damp. | Golduck keeps 68 HP. The target keeps all HP. | Golduck faints. The target loses HP. | [1df8af2c][game-1df8af2c] <!-- test health::explosion::player_damp_blocks_the_holders_own_explosion --> <!-- observed 0, expected 68 --> |
| Player. Mew gets Damp from Skill Swap. | Mew keeps 76 HP. The target keeps all HP. | Mew faints. The target loses HP. | [1df8af2c][game-1df8af2c] <!-- test health::explosion::player_damp_from_skill_swap_blocks_explosion --> <!-- observed 0, expected 76 --> |
| Opponent. Golduck starts with Damp. | Golduck keeps 68 HP. The target keeps all HP. | Golduck faints. The target loses HP. | [1df8af2c][game-1df8af2c] <!-- test health::explosion::opponent_damp_blocks_the_holders_own_explosion --> <!-- observed 0, expected 68 --> |
| Opponent. Mew gets Damp from Skill Swap. | Mew keeps 76 HP. The target keeps all HP. | Mew faints. The target loses HP. | [1df8af2c][game-1df8af2c] <!-- test health::explosion::opponent_damp_from_skill_swap_blocks_explosion --> <!-- observed 0, expected 76 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Only the target has Damp. The user has Swift Swim. | Both Pokémon keep all HP. |
| Both Pokémon have Damp. | Both Pokémon keep all HP. |
| Mew gets Swift Swim from Skill Swap. | Mew faints. The target loses HP. |
| The user has Mold Breaker or Neutralizing Gas. The target has Damp. | The user faints. The target loses HP. |

## Magic Guard against Aftermath

**Cause.** The [Aftermath routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L594-L610) checks for Damp and contact. It subtracts one quarter of maximum HP without a check for Magic Guard.

**Possible correction.** Check the attacker for Magic Guard before the ability message and the HP loss.

**Local check.** I used a copy of [3298be93][game-3298be93]. With this check, all 28 Aftermath tests passed.

In the [tests](../tests/battles/health/aftermath.rs), Clefairy has 145 HP.
Tackle removes the last HP of Electrode.
[Aftermath](https://bulbapedia.bulbagarden.net/wiki/Aftermath_(Ability)#Effect) causes indirect damage.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) must prevent this damage.
The [game description](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/abilities/descriptions.asm#L585-L588) limits damage to attacks.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Clefairy has Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 36 HP. | [1df8af2c][game-1df8af2c] <!-- test health::aftermath::player_magic_guard_prevents_aftermath_damage --> <!-- observed 36, expected 0 --> |
| Opponent. Clefairy has Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 36 HP. | [1df8af2c][game-1df8af2c] <!-- test health::aftermath::opponent_magic_guard_prevents_aftermath_damage --> <!-- observed 36, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. | Clefairy loses 36 HP. |
| Golduck has Damp or holds Protective Pads. | Golduck loses 0 HP. |
| Golduck uses Water Gun. | Golduck loses 0 HP. |
| Electrode survives the contact move. | The attacker loses 0 HP. |

## Ghost Curse against a substitute

**Cause.** The [Ghost branch](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/curse.asm#L12-L22) rejects a substitute before the game can apply Curse or charge the HP cost.

**Possible correction.** Remove only the substitute check from the Ghost branch. Keep the hidden target and existing Curse checks.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], I removed only the substitute check in the Ghost branch. All 54 Curse tests passed.

The [tests](../tests/battles/health/curse.rs) use the [Generation V rule](https://bulbapedia.bulbagarden.net/wiki/Curse_(move)#Generation_V) for a Ghost type.
Mew uses Substitute before Gastly uses Curse.
Mew has 132 HP after Substitute. Gastly has 105 HP.
The [game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L50-L58) specify the type of Curse.
They do not specify the effect on a substitute.
The reference game uses the earlier rule. Confirm the intended rule before a game change.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Gastly uses Curse. | Gastly has 53 HP. Mew has 89 HP. | Gastly keeps 105 HP. Mew keeps 132 HP. The move fails. | [1df8af2c][game-1df8af2c] <!-- test health::curse::player_a_substitute_does_not_block_a_ghost_curse --> <!-- observed (105, 132), expected (53, 89) --> |
| Opponent. Gastly uses Curse. | Gastly has 53 HP. Mew has 89 HP. | Gastly keeps 105 HP. Mew keeps 132 HP. The move fails. | [1df8af2c][game-1df8af2c] <!-- test health::curse::opponent_a_substitute_does_not_block_a_ghost_curse --> <!-- observed (105, 132), expected (53, 89) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew uses Protect or Splash. | Gastly has 53 HP. Mew has 132 HP. |
| Mew uses Dig or Fly. | Gastly keeps 105 HP. Mew keeps 175 HP. |
| Gastly uses Curse again on the same target. | Gastly pays no more HP. Mew loses another 43 HP. |

## Cud Chew with Leppa Berry

**Cause.** The [end of turn sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L65-L70) runs Cud Chew before it checks Leppa Berry. The [Cud Chew timer](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1381-L1401) starts one turn late.

**Possible correction.** Start the timer when the holder uses Leppa Berry. Check that the second recovery occurs at the end of turn 2.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the Leppa Berry routine cleared bit 7 of `BATTLE_VARS_CUD_CHEW_BERRY` after the first use. All 44 Leppa Berry checks passed. The second recovery occurred on turn 2.

In the [tests](../tests/battles/berries/leppa.rs), Farigiraf uses the last PP of Amnesia on turn 1.
Leppa Berry restores 10 PP on that turn.
[Cud Chew](https://bulbapedia.bulbagarden.net/wiki/Cud_Chew_(Ability)#Effect) must repeat the recovery at the end of turn 2.
The [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L151) skips moves with full PP.
Agility has one PP Up and a maximum of 36 PP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Agility needs 1 PP. | Agility has 36 PP on turn 2. | Agility keeps 35 PP on turn 2. It has 36 PP on turn 3. | [1df8af2c][game-1df8af2c] <!-- test berries::leppa::player_reuse_reaches_the_maximum_for_an_earlier_move --> <!-- observed 35, expected 36 --> |
| Player. Splash and Agility have full PP. | Amnesia has 20 PP on turn 2. | Amnesia keeps 10 PP on turn 2. It has 20 PP on turn 3. | [1df8af2c][game-1df8af2c] <!-- test berries::leppa::player_reuse_skips_two_full_moves --> <!-- observed 10, expected 20 --> |
| Player. Agility has 12 PP. | Agility has 22 PP on turn 2. | Agility keeps 12 PP on turn 2. It has 22 PP on turn 3. | [1df8af2c][game-1df8af2c] <!-- test berries::leppa::player_reuse_restores_at_most_ten_for_an_earlier_move --> <!-- observed 12, expected 22 --> |
| Opponent. Agility needs 1 PP. | Agility has 36 PP on turn 2. | Agility keeps 35 PP on turn 2. It has 36 PP on turn 3. | [1df8af2c][game-1df8af2c] <!-- test berries::leppa::opponent_reuse_reaches_the_maximum_for_an_earlier_move --> <!-- observed 35, expected 36 --> |
| Opponent. Splash and Agility have full PP. | Amnesia has 20 PP on turn 2. | Amnesia keeps 10 PP on turn 2. It has 20 PP on turn 3. | [1df8af2c][game-1df8af2c] <!-- test berries::leppa::opponent_reuse_skips_two_full_moves --> <!-- observed 10, expected 20 --> |
| Opponent. Agility has 12 PP. | Agility has 22 PP on turn 2. | Agility keeps 12 PP on turn 2. It has 22 PP on turn 3. | [1df8af2c][game-1df8af2c] <!-- test berries::leppa::opponent_reuse_restores_at_most_ten_for_an_earlier_move --> <!-- observed 12, expected 22 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Farigiraf has Sap Sipper. | The first recovery gives Amnesia 10 PP. There is no second recovery. |
| Bug Bite takes a Leppa Berry. Agility has 35 PP. | Agility gains 1 PP and keeps the PP Up. |
| Bug Bite takes a Leppa Berry. The first two moves have full PP. | Bug Bite gains 10 PP. |

## Enigma Berry at zero HP

**Cause.** The [Enigma Berry routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1824-L1851) excludes full HP. It still permits the Berry to restore HP after a knockout.

**Possible correction.** Stop at 0 HP before the Berry animation, item use, and recovery.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the Enigma Berry check stopped if the holder had 0 HP. All 34 tests passed. This includes recovery from 1 HP after Endure.

In the [tests](../tests/battles/berries/enigma.rs), the first name in each row identifies the attacker.
Eevee has a maximum of 130 HP.
An [Enigma Berry](https://bulbapedia.bulbagarden.net/wiki/Enigma_Berry#Effect) can restore one quarter of that amount after a super effective hit.
The [independent item rule](https://github.com/smogon/pokemon-showdown/blob/master/sim/pokemon.ts#L1681-L1684) prevents a Pokémon with 0 HP from eating this Berry.
The hit record shows 0 HP and no survival effect in each failure.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew uses Brick Break. Eevee has 80 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::enigma::player_a_knockout_cannot_consume_the_berry --> <!-- observed 32, expected 0 --> |
| Player. Aerodactyl uses Brick Break. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::enigma::player_a_lethal_physical_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |
| Player. Aerodactyl uses Aura Sphere. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::enigma::player_a_lethal_special_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |
| Opponent. Mew uses Brick Break. Eevee has 80 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::enigma::opponent_a_knockout_cannot_consume_the_berry --> <!-- observed 32, expected 0 --> |
| Opponent. Aerodactyl uses Brick Break. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::enigma::opponent_a_lethal_physical_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |
| Opponent. Aerodactyl uses Aura Sphere. Eevee has 1 HP. | Eevee stays at 0 HP and keeps the Berry. | Eevee uses the Berry and returns to 32 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::enigma::opponent_a_lethal_special_hit_keeps_the_holder_at_zero --> <!-- observed 32, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Eevee uses Endure against Brick Break. | Eevee survives with 1 HP. The Berry restores 32 HP. |
| Eevee uses Protect against Brick Break. | Eevee keeps 80 HP and the Berry. |
| Tackle removes the last HP. | Eevee stays at 0 HP and keeps the Berry. |
| The attacker has Unnerve. Brick Break removes the last HP. | Eevee stays at 0 HP and keeps the Berry. |

## Defense Berries behind a substitute

**Cause.** The [Berry routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3859-L3881) checks the move category. It does not check whether the substitute took the hit.

**Rule to confirm.** If a direct hit is necessary, check [which target took the hit](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1374-L1381) before changing the stat or using the Berry.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the game checked which target took the hit and the initial stat. All 92 [defense Berry checks](#contrary-at-the-upper-defense-limit) on that build passed.

The [tests](../tests/battles/berries/defense.rs) use [Kee Berry](https://bulbapedia.bulbagarden.net/wiki/Kee_Berry#Effect) for Defense.
They use [Maranga Berry](https://bulbapedia.bulbagarden.net/wiki/Maranga_Berry#Effect) for Special Defense.
Each row names the holder's side.
The [independent simulator](https://github.com/pkmn/ps/tree/main/sim) (`@pkmn/sim` 0.11.3) gave the expected results for generations VI through IX.
Confirm the rule for Polished Crystal.
Psyduck makes a substitute on turn 1.
On turn 2, the hit record shows no HP loss for Psyduck.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Seismic Toss. The substitute remains. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::player_kee_stays_held_behind_an_intact_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Player. Seismic Toss. The substitute breaks. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::player_kee_stays_held_behind_a_broken_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Player. Night Shade. The substitute remains. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::player_maranga_stays_held_behind_an_intact_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |
| Player. Night Shade. The substitute breaks. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::player_maranga_stays_held_behind_a_broken_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |
| Opponent. Seismic Toss. The substitute remains. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::opponent_kee_stays_held_behind_an_intact_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Opponent. Seismic Toss. The substitute breaks. | Defense stays at 0. Psyduck keeps the Kee Berry. | Defense rises to +1. Psyduck uses the Kee Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::opponent_kee_stays_held_behind_a_broken_substitute --> <!-- observed [0, 1, 0, 0, 0], expected [0, 0, 0, 0, 0] --> |
| Opponent. Night Shade. The substitute remains. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::opponent_maranga_stays_held_behind_an_intact_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |
| Opponent. Night Shade. The substitute breaks. | Special Defense stays at 0. Psyduck keeps the Maranga Berry. | Special Defense rises to +1. Psyduck uses the Maranga Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::opponent_maranga_stays_held_behind_a_broken_substitute --> <!-- observed [0, 0, 0, 0, 1], expected [0, 0, 0, 0, 0] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Seismic Toss hits Snorlax directly. | Kee Berry raises Defense to +1. |
| Dragon Rage hits Snorlax directly. | Maranga Berry raises Special Defense to +1. |
| Eevee uses Protect. | The item stays with Eevee. No stat changes. |

The [separate limit tests](failure-audit.md#berry-correction) check a direct hit with and without Contrary.
See the [upper Defense limit](#contrary-at-the-upper-defense-limit) for the separate Contrary case.

## Bug Bite against a substitute

**Cause.** The [move sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1276-L1299) checks the Berry before and after damage. The [item routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/bug_bite.asm#L1-L43) permits its use even when the attack hits a substitute.

**Possible correction.** Check for a substitute before damage. After damage, use the hit record so that a broken substitute still protects the Berry.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the routine checked the substitute before damage and used the hit record after damage. All 110 Bug Bite tests passed.

In the [tests](../tests/battles/berries/bug_bite.rs), Golbat has Inner Focus and 20 HP.
Snorlax makes a substitute on turn 1.
The hit record for turn 2 shows that the substitute took the hit.
[Bug Bite](https://bulbapedia.bulbagarden.net/wiki/Bug_Bite_(move)#Effect) must leave the Berry with Snorlax in this case.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Level 20 Golbat. The substitute remains. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::bug_bite::player_an_intact_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |
| Player. Level 90 Golbat. The substitute breaks. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::bug_bite::player_a_broken_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |
| Opponent. Level 20 Golbat. The substitute remains. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::bug_bite::opponent_an_intact_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |
| Opponent. Level 90 Golbat. The substitute breaks. | Golbat keeps 20 HP. Snorlax keeps the Oran Berry. | Golbat eats the Oran Berry and has 30 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::bug_bite::opponent_a_broken_substitute_prevents_theft --> <!-- observed 30, expected 20 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Golbat has Infiltrator. | Golbat hits Snorlax directly and has 30 HP. The substitute remains. |
| Snorlax uses Protect. | Snorlax keeps the Oran Berry. Mew keeps 50 HP. |
| Mew misses. | Snorlax keeps the Oran Berry. Mew keeps 50 HP. |
| Mew hits Snorlax directly. | Mew consumes the Oran Berry and has 60 HP. |

## Pickup after the turn of use

**Cause.** [Pickup](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1461-L1500) reads the other member's [item record](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L324-L340). The record can contain a Berry from a previous turn.

**Possible correction.** Check the turn of use before Pickup transfers the item. Keep the older record for Harvest.

In the [tests](../tests/battles/berries/pickup.rs), Teddiursa has Pickup.
The other side uses an Oran Berry on turn 1.
[Pickup](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#In_battle) can collect the Berry only on the turn of use.
The [independent simulator](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L3239-L3252) gave the expected result in generations VII through IX.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew used Belly Drum. Teddiursa enters on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [1df8af2c][game-1df8af2c] <!-- test berries::pickup::player_a_new_user_cannot_collect_from_the_previous_turn --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |
| Player. Eevee removes Metal Coat with Knock Off on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [1df8af2c][game-1df8af2c] <!-- test berries::pickup::player_a_free_slot_one_turn_late_does_not_allow_pickup --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |
| Opponent. Mew used Belly Drum. Teddiursa enters on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [1df8af2c][game-1df8af2c] <!-- test berries::pickup::opponent_a_new_user_cannot_collect_from_the_previous_turn --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |
| Opponent. Eevee removes Metal Coat with Knock Off on turn 2. | Teddiursa has no item after turn 2. | Teddiursa holds an Oran Berry after turn 2. | [1df8af2c][game-1df8af2c] <!-- test berries::pickup::opponent_a_free_slot_one_turn_late_does_not_allow_pickup --> <!-- observed ORAN_BERRY, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Teddiursa enters on the turn that Mew uses Belly Drum. | Teddiursa gets the Oran Berry. |
| Teddiursa keeps Metal Coat. | Teddiursa cannot collect the Berry. |
| Teddiursa has Quick Feet. | Teddiursa gets no item after Knock Off. |
| Harvest fails on the first turn. The next roll succeeds. | Harvest restores the Berry on turn 2. |

## Explosion after Unnerve ends

**Cause.** The [Explosion routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/explosion.asm#L12-L35) sets the user's HP to 0 before the Berry checks. The [item check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L1026-L1040) can leave the other side active. The [Speed routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L348-L374) ignores stat changes after a knockout.

**Possible correction.** Save the side that used Explosion. Restore it after both item checks and before the game applies damage.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the game saved the attacking side before the two item checks. It restored that side after both checks. All 90 Explosion and Unnerve tests passed.

In the [two-turn test](../tests/battles/berries/explosion.rs), [Mew](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/mew.asm#L21) and [Ekans](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/ekans.asm) start at level 50 with full HP and no items.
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
| Player. Mew moves first. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::player_faster_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Player. Mew has −2 Speed and moves second. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::player_slower_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Player. Mew moves first. Ekans has 50 HP and no item. | The target has 0 HP after Explosion. | The target keeps 50 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::player_faster_mew_with_unnerve_damages_a_target_without_a_berry --> <!-- observed 50, expected 0 --> |
| Player. Ekans recovers to 60 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 60 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::player_faster_mew_with_unnerve_damages_the_berry_holder --> <!-- observed 60, expected 0 --> |
| Player. Ekans uses Endure and recovers to 60 HP. | The target has 1 HP after Explosion. | The target keeps 60 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::player_faster_mew_with_unnerve_respects_endure --> <!-- observed 60, expected 1 --> |
| Opponent Aerodactyl uses Explosion. Eevee recovers to 70 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 70 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::unnerve::player_explosion_releases_oran_before_lethal_damage --> <!-- observed 70, expected 0 --> |
| Opponent Aerodactyl uses Explosion. Eevee uses Endure and recovers to 70 HP. | The target has 1 HP after Explosion. | The target keeps 70 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::unnerve::player_explosion_releases_oran_before_endure_takes_damage --> <!-- observed 70, expected 1 --> |
| Opponent. Mew moves first. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Opponent. Mew has −2 Speed and moves second. Ekans has 110 HP. | The target has 0 HP after Explosion. | The target keeps 110 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::opponent_slower_mew_with_unnerve_knocks_out_full_health_ekans --> <!-- observed 110, expected 0 --> |
| Opponent. Mew moves first. Ekans has 50 HP and no item. | The target has 0 HP after Explosion. | The target keeps 50 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_damages_a_target_without_a_berry --> <!-- observed 50, expected 0 --> |
| Opponent. Ekans recovers to 60 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 60 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_damages_the_berry_holder --> <!-- observed 60, expected 0 --> |
| Opponent. Ekans uses Endure and recovers to 60 HP. | The target has 1 HP after Explosion. | The target keeps 60 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::explosion::opponent_faster_mew_with_unnerve_respects_endure --> <!-- observed 60, expected 1 --> |
| Player Aerodactyl uses Explosion. Eevee recovers to 70 HP before the hit. | The target has 0 HP after Explosion. | The target keeps 70 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::unnerve::opponent_explosion_releases_oran_before_lethal_damage --> <!-- observed 70, expected 0 --> |
| Player Aerodactyl uses Explosion. Eevee uses Endure and recovers to 70 HP. | The target has 1 HP after Explosion. | The target keeps 70 HP. | [1df8af2c][game-1df8af2c] <!-- test berries::unnerve::opponent_explosion_releases_oran_before_endure_takes_damage --> <!-- observed 70, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew takes Shed Skin from Ekans. | Explosion removes all 110 HP of Ekans. |
| Mew takes Unnerve from Persian, which has higher Speed before stat changes. | Explosion causes a knockout. Endure leaves 1 HP. |
| Ekans uses Protect. | Ekans keeps the HP that the Oran Berry restored. |
| Aerodactyl faints from Dragon Rage. | Unnerve ends. Eevee can use its Berry. |

## Unburden after item loss

**Cause.** The [item consumption routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3202-L3211) sets the flag for [Unburden](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1197-L1204). Removal and transfer can leave the flag clear when the holder loses its item.

**Possible correction.** Set the flag after a successful item loss if the active holder has Unburden and no replacement item.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], Knock Off updated the target's flag. Thief and Trick updated both flags after the transfer. All 78 Unburden tests and 15 checks for related moves and abilities passed.

In the [tests](../tests/battles/ownership/unburden.rs), the first name identifies Hitmonlee's side.
Hitmonlee has 107 Speed.
The [game description](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/abilities/descriptions.asm#L530-L533) specifies a Speed increase after item loss.
[Unburden](https://bulbapedia.bulbagarden.net/wiki/Unburden_(Ability)#Effect) doubles Speed until the user gets another item, leaves the field, or loses the ability.
The tests check the item in both the active record and the party before they check Speed.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Knock Off removes Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_knock_off_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Mew uses Thief to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_thief_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Mew uses Trick to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_trick_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Hitmonlee gives Metal Coat to Mew with Trick. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_giving_an_item_with_trick_doubles_speed --> <!-- observed 107, expected 214 --> |
| Player. Sneasel takes Metal Coat with Pickpocket. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_pickpocket_doubles_the_attackers_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Knock Off removes Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_knock_off_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Mew uses Thief to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_thief_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Mew uses Trick to take Metal Coat. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_trick_with_unburden_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Hitmonlee gives Metal Coat to Mew with Trick. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_giving_an_item_with_trick_doubles_speed --> <!-- observed 107, expected 214 --> |
| Opponent. Sneasel takes Metal Coat with Pickpocket. | Hitmonlee has 214 Speed. | Hitmonlee has 107 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_pickpocket_doubles_the_attackers_speed --> <!-- observed 107, expected 214 --> |
| Player. Knock Off removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_knock_off_changes_next_turn_order_with_unburden --> <!-- observed Opponent, expected Player --> |
| Player. Thief removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_thief_changes_next_turn_order_with_unburden --> <!-- observed Opponent, expected Player --> |
| Opponent. Knock Off removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_knock_off_changes_next_turn_order_with_unburden --> <!-- observed Player, expected Opponent --> |
| Opponent. Thief removes Oran Berry. | Hitmonlee moves first on turn 2. | Mew moves first on turn 2. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_thief_changes_next_turn_order_with_unburden --> <!-- observed Player, expected Opponent --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Hitmonlee uses an Oran Berry or White Herb. | Speed increases to 214. |
| A hit breaks Air Balloon. | Speed increases to 214. |
| Bug Bite takes the Oran Berry. | Speed increases to 214. |
| Mew exchanges two held items with Trick. | Speed stays at 107. |
| Hitmonlee has Limber. | Speed stays at 107 after item loss. |

## Unburden after item receipt

**Cause.** [Thief](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/thief.asm#L16-L51) and [Trick](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/trick.asm#L23-L48) update the item. The [Speed routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1197-L1204) still sees the Unburden flag from the earlier loss.

**Possible correction.** Clear the flag when the holder receives an item. Check both participants after an exchange.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the [item transfer change](#unburden-after-item-loss) cleared the flag for each new holder. All six checks below passed.

In the [tests](../tests/battles/ownership/unburden.rs), the first name identifies Hitmonlee's side.
Hitmonlee uses an Oran Berry on turn 1.
Its Speed increases from 107 to 214.
Hitmonlee moves first on turn 2.
After it gets Metal Coat, [Unburden](https://bulbapedia.bulbagarden.net/wiki/Unburden_(Ability)#Effect) must stop.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Hitmonlee uses Thief. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_thief_cancels_the_boost_after_receipt --> <!-- observed 214, expected 107 --> |
| Player. Hitmonlee uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_using_trick_to_take_an_item_cancels_the_boost --> <!-- observed 214, expected 107 --> |
| Player. Mew uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::player_receiving_an_item_via_trick_cancels_the_boost --> <!-- observed 214, expected 107 --> |
| Opponent. Hitmonlee uses Thief. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_thief_cancels_the_boost_after_receipt --> <!-- observed 214, expected 107 --> |
| Opponent. Hitmonlee uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_using_trick_to_take_an_item_cancels_the_boost --> <!-- observed 214, expected 107 --> |
| Opponent. Mew uses Trick. | Hitmonlee has 107 Speed. | Hitmonlee has 214 Speed. | [1df8af2c][game-1df8af2c] <!-- test ownership::unburden::opponent_receiving_an_item_via_trick_cancels_the_boost --> <!-- observed 214, expected 107 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Hitmonlee keeps the empty slot. | Speed stays at 214. |
| Hitmonlee leaves the field and returns. | Speed returns to 107. |
| Hitmonlee starts without an item and gets Metal Coat. | Speed stays at 107. |

## Item loss through a substitute

**Cause.** [Knock Off](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/knock_off.asm#L1-L20) and [Thief](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/thief.asm#L1-L16) check the substitute after damage. A hit that breaks the substitute clears its flag before either check.

**Possible correction.** Check [which target took the hit](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1374-L1381) before removing or transferring the item. Keep the direct hit controls.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], Thief and the final step of Knock Off used `CheckSubHit`. The first step of Knock Off still checked the active substitute. All 30 tests for item transfers and substitutes passed.

In the [tests](../tests/battles/ownership/substitute.rs), Golbat attacks a substitute on turn 2.
Each row names the side that uses Golbat.
[Knock Off](https://bulbapedia.bulbagarden.net/wiki/Knock_Off_(move)#Effect) and [Thief](https://bulbapedia.bulbagarden.net/wiki/Thief_(move)#Effect) require a hit on the holder.
[Pickpocket](https://bulbapedia.bulbagarden.net/wiki/Pickpocket_(Ability)#Effect) now requires contact with Sneasel. Both substitute cases pass on each side.
The hit record shows that the substitute took all the damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Knock Off breaks the substitute. | Snorlax keeps Metal Coat. | Snorlax loses Metal Coat. | [1df8af2c][game-1df8af2c] <!-- test ownership::substitute::player_knock_off_is_blocked_when_the_substitute_breaks --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Player. Thief breaks the substitute. | Golbat has no item. Snorlax keeps Metal Coat. | Golbat takes Metal Coat. | [1df8af2c][game-1df8af2c] <!-- test ownership::substitute::player_thief_is_blocked_when_the_substitute_breaks --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Opponent. Knock Off breaks the substitute. | Snorlax keeps Metal Coat. | Snorlax loses Metal Coat. | [1df8af2c][game-1df8af2c] <!-- test ownership::substitute::opponent_knock_off_is_blocked_when_the_substitute_breaks --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| Opponent. Thief breaks the substitute. | Golbat has no item. Snorlax keeps Metal Coat. | Golbat takes Metal Coat. | [1df8af2c][game-1df8af2c] <!-- test ownership::substitute::opponent_thief_is_blocked_when_the_substitute_breaks --> <!-- observed METAL_COAT, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The substitute survives Thief or Knock Off. | Snorlax keeps Metal Coat. |
| Golbat uses Trick against the substitute. | Both sides keep their items. |
| Golbat has Infiltrator. | Each test gives the same result as a direct hit. |
| Golbat uses Tackle without a substitute. | Pickpocket gives Metal Coat to Sneasel. |

The [change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L642) mentions a correction for Knock Off and Substitute.

## Armor Suit on ordinary Mewtwo

**Cause.** The [essential item table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1520-L1522) names only armored Mewtwo. The [form check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1514-L1518) excludes ordinary Mewtwo from the restriction.

**Possible correction.** Check the species for either participant before permitting a transfer of Armor Suit. Include both forms of Mewtwo.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the table used `species_battle_item ARMOR_SUIT, MEWTWO` without the form parameter. All 36 checks in this group passed.

The [item rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1458-L1468) protects Armor Suit if either Pokémon is Mewtwo.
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
| Mewtwo uses Trick on wild Magikarp. The player runs. | Mewtwo leaves without an item. | Ordinary Mewtwo leaves with Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::plain_mewtwo_cannot_take_the_suit_via_wild_magikarp --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Mewtwo uses Trick on a wild Mew that holds Armor Suit. | Mewtwo leaves with Metal Coat. | Ordinary Mewtwo leaves with Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::plain_mewtwo_cannot_leave_a_wild_battle_with_the_suit --> <!-- observed ARMOR_SUIT, expected METAL_COAT --> |
| Player. Mew offers Armor Suit to Mewtwo with Trick. | Mew keeps Armor Suit. | Mew gets Metal Coat. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::player_mew_cannot_give_the_suit_to_plain_mewtwo --> <!-- observed METAL_COAT, expected ARMOR_SUIT --> |
| Opponent. Mew offers Armor Suit to Mewtwo with Trick. | Mew keeps Armor Suit. | Mew gets Metal Coat. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::opponent_mew_cannot_give_the_suit_to_plain_mewtwo --> <!-- observed METAL_COAT, expected ARMOR_SUIT --> |
| Player. Mewtwo uses Trick on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::player_trick_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Opponent. Mewtwo uses Trick on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::opponent_trick_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Player. Mewtwo uses Thief on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::player_thief_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Opponent. Mewtwo uses Thief on Mew. | Mewtwo gets no item. | Mewtwo gets Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::opponent_thief_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed ARMOR_SUIT, expected NO_ITEM --> |
| Player. Mewtwo uses Knock Off on Mew. | Mew keeps Armor Suit. | Mew loses Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::player_knock_off_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed NO_ITEM, expected ARMOR_SUIT --> |
| Opponent. Mewtwo uses Knock Off on Mew. | Mew keeps Armor Suit. | Mew loses Armor Suit. | [1df8af2c][game-1df8af2c] <!-- test ownership::armor_suit::opponent_knock_off_cannot_remove_the_suit_for_plain_mewtwo --> <!-- observed NO_ITEM, expected ARMOR_SUIT --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Kadabra takes the place of Mewtwo against Magikarp. | Kadabra leaves with Armor Suit. |
| Armored Mewtwo holds Armor Suit. | Trick, Thief, and Knock Off cannot remove Armor Suit. |
| Alakazam uses Trick or Thief on Mew. | Alakazam gets Armor Suit. |
| Alakazam uses Knock Off on Mew. | Mew loses Armor Suit. |

## Berry use after Trick

**Cause.** The [exchange routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/trick.asm#L40-L67) changes both item records. The [Berry check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L1026-L1038) can wait until the end of the turn. The next attack can occur first.

**Possible correction.** Check both new holders immediately after the exchange. Use the conditions for each Berry.

The [Trick tests](../tests/battles/ownership/trick.rs) give a Berry to a Pokémon that can use it immediately.
The first column identifies the side that uses Trick.
The exchange succeeds in each case.
The next action can occur before the Berry takes effect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_taking_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |
| Opponent. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_taking_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |
| Player. Snorlax gets Sitrus at 117 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 58 HP. | Attack stays at 0. Snorlax recovers to 175 HP after the failure. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_sitrus_lets_snorlax_use_belly_drum_at_117_hp --> <!-- observed 0, expected 6 --> |
| Opponent. Snorlax gets Sitrus at 117 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 58 HP. | Attack stays at 0. Snorlax recovers to 175 HP after the failure. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_sitrus_lets_snorlax_use_belly_drum_at_117_hp --> <!-- observed 0, expected 6 --> |
| Player. Snorlax gets Oran at 108 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 1 HP. | Attack stays at 0. Snorlax recovers to 118 HP after the failure. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_oran_lets_snorlax_use_belly_drum_at_108_hp --> <!-- observed 0, expected 6 --> |
| Opponent. Snorlax gets Oran at 108 HP and uses Belly Drum. | Attack reaches +6. Snorlax has 1 HP. | Attack stays at 0. Snorlax recovers to 118 HP after the failure. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_oran_lets_snorlax_use_belly_drum_at_108_hp --> <!-- observed 0, expected 6 --> |
| Player. Snorlax gets Chesto while asleep and tries to use Curse. | Snorlax wakes up and Attack reaches +1. | Snorlax misses its turn. Attack stays at 0. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_chesto_wakes_snorlax_in_time_to_use_curse --> <!-- observed 0, expected 1 --> |
| Opponent. Snorlax gets Chesto while asleep and tries to use Curse. | Snorlax wakes up and Attack reaches +1. | Snorlax misses its turn. Attack stays at 0. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_chesto_wakes_snorlax_in_time_to_use_curse --> <!-- observed 0, expected 1 --> |
| Player. Eevee gets Rawst before Splash. | The burn clears before Splash. | Eevee still has a burn when it uses Splash. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_giving_rawst_cures_a_burn_before_splash --> <!-- observed Burn, expected Healthy --> |
| Opponent. Eevee gets Rawst before Splash. | The burn clears before Splash. | Eevee still has a burn when it uses Splash. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_giving_rawst_cures_a_burn_before_splash --> <!-- observed Burn, expected Healthy --> |
| Player. Snorlax gets Sitrus at 117 HP before Splash. | Snorlax has 175 HP before Splash. | Snorlax has 117 HP before Splash. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_giving_sitrus_at_half_hp_heals_before_splash --> <!-- observed 117, expected 175 --> |
| Opponent. Snorlax gets Sitrus at 117 HP before Splash. | Snorlax has 175 HP before Splash. | Snorlax has 117 HP before Splash. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_giving_sitrus_at_half_hp_heals_before_splash --> <!-- observed 117, expected 175 --> |
| Player. Mew takes Sitrus before Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_taking_sitrus_first_heals_at_half_hp --> <!-- observed 87, expected 130 --> |
| Opponent. Mew takes Sitrus before Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_taking_sitrus_first_heals_at_half_hp --> <!-- observed 87, expected 130 --> |
| Player. Mew takes Sitrus after Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::player_taking_sitrus_last_heals_at_half_hp --> <!-- observed 87, expected 130 --> |
| Opponent. Mew takes Sitrus after Splash. | Mew has 130 HP before residual effects. | Mew has 87 HP at this check. | [1df8af2c][game-1df8af2c] <!-- test ownership::trick::opponent_taking_sitrus_last_heals_at_half_hp --> <!-- observed 87, expected 130 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew takes Metal Coat instead of Sitrus at 87 HP. | Seismic Toss causes Mew to faint. |
| Snorlax gets Metal Coat at 117 HP, then at 118 HP in a separate battle. | Belly Drum fails at 117 HP and succeeds at 118 HP. |
| Snorlax gets Oran at 107 HP. | Belly Drum fails. Even with Oran, Snorlax has only 117 HP. |
| Snorlax gets Rawst while asleep. | Snorlax stays asleep and misses its turn. |
| Mew takes Sitrus at 88 HP, or Snorlax gets Sitrus at 118 HP. | The new holder keeps the Berry. |

## Berry use during Thief

**Cause.** The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1750-L1755) lets the target use its Berry before the [theft command](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/effects.asm#L1538-L1545). After a transfer, the new holder can also wait too long for the effect.

**Possible correction.** Reserve the item before recovery only if the user can take it. Check the new holder immediately after the transfer.

The [Thief tests](../tests/battles/ownership/thief.rs) check two separate effects.
First, Thief can take an HP Berry before the target uses it.
Second, the new holder can use the Berry before the next move.
The first column identifies the side that uses Thief.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Grimer holds Oran. Thief takes 47 of its 124 HP. | Grimer has 77 HP. Mew takes Oran. | Grimer eats Oran and has 87 HP. Mew gets no item. | [1df8af2c][game-1df8af2c] <!-- test ownership::thief::player_thief_takes_oran_before_recovery --> <!-- observed 87, expected 77 --> |
| Opponent. Grimer holds Oran. Thief takes 47 of its 124 HP. | Grimer has 77 HP. Mew takes Oran. | Grimer eats Oran and has 87 HP. Mew gets no item. | [1df8af2c][game-1df8af2c] <!-- test ownership::thief::opponent_thief_takes_oran_before_recovery --> <!-- observed 87, expected 77 --> |
| Player. Mew takes Sitrus at 87 HP. | Mew has 130 HP before Splash. | Mew has 87 HP before Splash. | [1df8af2c][game-1df8af2c] <!-- test ownership::thief::player_stolen_sitrus_heals_at_half_hp_before_splash --> <!-- observed 87, expected 130 --> |
| Opponent. Mew takes Sitrus at 87 HP. | Mew has 130 HP before Splash. | Mew has 87 HP before Splash. | [1df8af2c][game-1df8af2c] <!-- test ownership::thief::opponent_stolen_sitrus_heals_at_half_hp_before_splash --> <!-- observed 87, expected 130 --> |
| Player. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [1df8af2c][game-1df8af2c] <!-- test ownership::thief::player_stolen_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |
| Opponent. Mew takes Sitrus at 87 HP. Seismic Toss costs 90 HP. | Mew survives with 40 HP. | Mew faints with 0 HP. | [1df8af2c][game-1df8af2c] <!-- test ownership::thief::opponent_stolen_sitrus_saves_mew_from_seismic_toss --> <!-- observed 0, expected 40 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Grimer starts at 125 HP. | Grimer has 78 HP after the hit. Mew takes Oran. |
| Grimer starts at 124 HP and has Sticky Hold. | Grimer eats Oran and has 87 HP. |
| Mew holds Silk Scarf in a Trainer battle. | Grimer can eat Oran at 77 HP. |
| Mew takes Sitrus at 88 HP. | Mew keeps Sitrus. |
| Mew takes Metal Coat at 87 HP. | Seismic Toss causes Mew to faint. |

## Honey Gather at the level limits

**Cause.** The [Honey Gather routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2350-L2364) adds 9 to the level. It [divides](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/math.asm#L16-L28) the sum by the roll plus 1. The comparison accepts 11 or more. At level 100, only nine of the 20 rolls succeed.

**Possible correction.** Change `cp 11` to `cp 10`. This gives one successful roll for each group of ten levels.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the comparison used `cp 10`. All 66 Honey Gather tests in the post-battle group passed. This includes both sides of each threshold.

The [Honey Gather tests](../tests/battles/post_battle/honey_gather.rs) put Teddiursa in the second party slot with no item.
Mew wins the battle. Teddiursa stays at its initial level.
Each check uses one of the 20 values from 0 to 19.
The [documented rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2343-L2349) gives one successful value at levels 1 to 10.
Each subsequent group of ten levels adds one successful value.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Teddiursa is at level 1. The roll is 0. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_001_gets_honey_on_roll_0 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 11. The roll is 1. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_011_gets_honey_on_roll_1 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 21. The roll is 2. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_021_gets_honey_on_roll_2 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 31. The roll is 3. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_031_gets_honey_on_roll_3 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 41. The roll is 4. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_041_gets_honey_on_roll_4 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 51. The roll is 5. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_051_gets_honey_on_roll_5 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 61. The roll is 6. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_061_gets_honey_on_roll_6 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 71. The roll is 7. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_071_gets_honey_on_roll_7 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 81. The roll is 8. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_081_gets_honey_on_roll_8 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 91. The roll is 9. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_091_gets_honey_on_roll_9 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |
| Teddiursa is at level 100. The roll is 9. | Teddiursa gets Sweet Honey. | The item slot stays empty. | [1df8af2c][game-1df8af2c] <!-- test post_battle::honey_gather::level_100_gets_honey_on_roll_9 --> <!-- observed NO_ITEM, expected SWEET_HONEY --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Level 2, roll 0. | Teddiursa gets Sweet Honey. |
| Level 11, roll 0. | Teddiursa gets Sweet Honey. |
| Level 13, roll 1. | Teddiursa gets Sweet Honey. |
| Level 91 or 100, roll 8. | Teddiursa gets Sweet Honey. |
| Level 91 or 100, roll 10. | The item slot stays empty. |

## Counter and Mirror Coat

**Cause.** The [hit routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2519-L2551) sets the damage category before the [substitute check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2701-L2703). [Counter and Mirror Coat](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/counter.asm#L1-L25) then accept the hit even when the holder lost no HP.

**Possible correction.** Set the category for return damage only if the holder took the hit. Keep the existing check for Infiltrator.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the game checked the substitute before it recorded the damage category. All 32 tests in the substitute group passed.

The [tests](../tests/battles/counterattacks/substitute.rs) give Wobbuffet a substitute with 66 HP.
The side in each row is the side of Wobbuffet.
Wobbuffet keeps all 199 HP during the hit.
Only [direct damage](mechanics.md#counter-and-mirror-coat) to Wobbuffet can cause a return hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Counter after Seismic Toss at level 50. The substitute loses 50 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 100 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_counter_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 50. The substitute loses 50 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 100 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_counter_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Player. Counter after Seismic Toss at level 65. The substitute loses 65 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 130 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_counter_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 65. The substitute loses 65 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 130 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_counter_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Player. Counter after Seismic Toss at level 66. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_counter_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 66. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_counter_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Player. Counter after Seismic Toss at level 67. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_counter_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Counter after Seismic Toss at level 67. The substitute loses 66 HP. | Counter fails. The attacker loses 0 HP. | Counter hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_counter_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 50. The substitute loses 50 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 100 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_mirror_coat_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 50. The substitute loses 50 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 100 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_mirror_coat_cannot_return_a_hit_on_the_users_substitute --> <!-- observed 100, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 65. The substitute loses 65 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 130 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_mirror_coat_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 65. The substitute loses 65 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 130 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_mirror_coat_fails_when_the_substitute_survives --> <!-- observed 130, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 66. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_mirror_coat_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 66. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_mirror_coat_fails_when_the_substitute_takes_exact_damage --> <!-- observed 132, expected 0 --> |
| Player. Mirror Coat after Night Shade at level 67. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::player_mirror_coat_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |
| Opponent. Mirror Coat after Night Shade at level 67. The substitute loses 66 HP. | Mirror Coat fails. The attacker loses 0 HP. | Mirror Coat hits. The attacker loses 132 HP. | [1df8af2c][game-1df8af2c] <!-- test counterattacks::substitute::opponent_mirror_coat_fails_when_the_substitute_takes_excess_damage --> <!-- observed 132, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Seismic Toss or Night Shade at level 66 without a substitute | Wobbuffet loses 66 HP. The attacker loses 132 HP. |
| Crobat with Infiltrator at level 50 | Wobbuffet loses 50 HP. The substitute keeps 66 HP. Crobat loses 100 HP. |
| A substitute on the attacker | The substitute takes the return hit. Infiltrator on the user of the return move lets the hit go through. |

**Independent comparison.** [@pkmn/sim 0.11.3](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3) gave the same results for generations VI through IX.
At levels 65, 66, and 67, a hit on the substitute gave 0 HP of return damage.
With Infiltrator, the return damage was 130, 132, and 134 HP.

**Other build.** A local copy of [8d20fd09][game-8d20fd09] omitted the category flag when the substitute took the hit.
All 194 tests for Counter and Mirror Coat passed on that copy.

## Contrary at the upper Defense limit

**Cause.** The [Berry routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3859-L3881) attempts the stat increase before it checks for failure. Contrary permits a decrease at +6. The game then consumes the Berry.

**Possible correction.** Check the original stage before the attempt. Keep the Berry at +6. Use the correct stat for each Berry.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the Berry routine returned before the stat change at +6. It also checked which target took the hit. All 92 [defense tests](../tests/battles/berries/defense.rs) on that build passed.

The [tests](../tests/battles/berries/defense.rs) use Shuckle with Contrary against Mew.
The side in each row identifies Shuckle.
The [Contrary rule](https://wiki.pokemonwiki.com/wiki/あまのじゃく) excludes both limits for [Kee Berry](https://wiki.pokemonwiki.com/wiki/アッキのみ) and [Maranga Berry](https://wiki.pokemonwiki.com/wiki/タラプのみ).
The [audit](failure-audit.md#berry-correction) explains the difference from the simulator.
Confirm that Polished Crystal uses this exception.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Contrary, Kee Berry, and Seismic Toss. | Defense stays at +6. Shuckle keeps Kee Berry. | Defense drops to +5. Shuckle uses Kee Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::player_kee_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, KEE_BERRY) --> |
| Opponent. Contrary, Kee Berry, and Seismic Toss. | Defense stays at +6. Shuckle keeps Kee Berry. | Defense drops to +5. Shuckle uses Kee Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::opponent_kee_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, KEE_BERRY) --> |
| Player. Contrary, Maranga Berry, and Dragon Rage. | Special Defense stays at +6. Shuckle keeps Maranga Berry. | Special Defense drops to +5. Shuckle uses Maranga Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::player_maranga_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, MARANGABERRY) --> |
| Opponent. Contrary, Maranga Berry, and Dragon Rage. | Special Defense stays at +6. Shuckle keeps Maranga Berry. | Special Defense drops to +5. Shuckle uses Maranga Berry. | [1df8af2c][game-1df8af2c] <!-- test berries::defense::opponent_maranga_stays_held_at_plus_six_with_contrary --> <!-- observed (5, NO_ITEM), expected (6, MARANGABERRY) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Contrary at −6 | Shuckle keeps the Berry. The stat stays at −6. |
| Contrary at −5 or +5 | Shuckle uses the Berry. The stat drops to −6 or +4. |
| Solid Rock at +6 | Shuckle keeps the Berry. The stat stays at +6. |
| Solid Rock at +5 | Shuckle uses the Berry. The stat increases to +6. |

On the player side, the game shows `The Kee Berry lowered Shuckle's Defense!` or `The MarangaBerry lowered Shuckle's Sp.Def!`.

The reference game passed 80 of the 92 checks. The 12 failures include [eight substitute checks](#defense-berries-behind-a-substitute) and the four checks above.

## Gyro Ball power

**Cause.** The [power calculation](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/gyro_ball.asm#L42-L65) limits the quotient to the range 1 to 150. It omits the extra point for a positive quotient below 150.

**Possible correction.** Add 1 to the quotient before the upper limit check. Keep the maximum at 150.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the routine added 1 when the quotient was below 150. All 5 Gyro Ball tests passed.

The [tests](../tests/battles/moves/gyro_ball.rs) use two Mew at level 50. The attacker has 119 Attack. The target has 120 Defense.
The damage roll gives 100%. Neither hit is critical.
The [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/wiki/ジャイロボール) and [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Gyro_Ball_(move)#Effect) give the same calculation.
Multiply the target’s Speed by 25. Divide by the user’s Speed and discard the fraction.
Add one to the result. Limit the power to 150.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Both Speed values are 120. | Power 26 gives 13 HP of damage. The target keeps 162 HP. | The target loses 12 HP and keeps 163 HP. | [1df8af2c][game-1df8af2c] <!-- test moves::gyro_ball::equal_speed_gives_power_twenty_six --> <!-- observed 12, expected 13 --> |
| Agility increases the target’s Speed to 240. The user has 120 Speed. | Power 51 gives 24 HP of damage. The target keeps 151 HP. | The target loses 23 HP and keeps 152 HP. | [1df8af2c][game-1df8af2c] <!-- test moves::gyro_ball::twice_the_target_speed_gives_power_fifty_one --> <!-- observed 23, expected 24 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Equal Speed. Attack and Defense are both 120. | The target loses 13 HP. Powers 25 and 26 give the same result. |
| Double target Speed. Attack and Defense are both 120. | The target loses 24 HP. Powers 50 and 51 give the same result. |
| The target has more than six times the user’s Speed. | Damage agrees with the power limit of 150. |

[Pokémon Database](https://pokemondb.net/move/gyro-ball) also omits the increase in the displayed formula.
The [simulator](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3) gives powers 26 and 51 for generations IV through IX.

## Affection and survival priority

**Cause.** The [survival routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2703-L2752) checks affection after Endure but before Sturdy, Focus Sash, and Focus Band. A successful affection check stops the other checks.

**Possible correction.** Check affection only after the ability and held item checks fail. Keep Endure first.

The [survival tests](../tests/battles/protection/survival.rs) use a level 5 Onix with 180 friendship and full HP.
Mew uses Dragon Rage. An affection roll of 1 can save Onix. A roll of 2 cannot.
Focus Band uses a roll from 0 to 99. A roll of 9 can save Onix. A roll of 10 cannot.

The [Japanese affection article](https://wiki.pokemonwiki.com/wiki/なかよし度) puts Endure, Sturdy, Focus Sash and Focus Band before affection.
In each failure, Onix has 1 HP. The message identifies the effect that saved it.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Rock Head and Focus Sash. Affection roll 1. | The Sash saves Onix. The game consumes it and names it in the message. | Affection saves Onix. Onix keeps the Sash. | [1df8af2c][game-1df8af2c] <!-- test protection::survival::focus_sash_precedes_a_successful_affection_roll --> <!-- observed FOCUS_SASH, expected NO_ITEM --> |
| Rock Head and Focus Band. Band roll 9 and affection roll 1. | The game names Focus Band. Onix keeps the item. | The game shows the affection message. Onix keeps the Band. | [1df8af2c][game-1df8af2c] <!-- test protection::survival::focus_band_precedes_a_successful_affection_roll --> <!-- observed missing message "Onix hung on with Focus Band!" in [ --> |
| Sturdy without an item. Affection roll 1. | The game reports that Onix endured the hit. | The game shows the affection message. | [1df8af2c][game-1df8af2c] <!-- test protection::survival::sturdy_precedes_a_successful_affection_roll --> <!-- observed missing message "Onix endured the hit!" in [ --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use affection roll 2 with each of the same three effects. | The Sash, the Band or Sturdy saves Onix and gives the correct message. |
| Use Band roll 10 and affection roll 1. | Affection saves Onix. The game skips the check for Focus Band. |
| Use Band roll 10 and affection roll 2. | Onix faints. |
| Use Endure with a Focus Sash. | Endure saves Onix and the Sash stays with it. |

The reference game passed 46 of 49 [survival tests](../tests/battles/protection/survival.rs).
It now checks Sturdy before the Focus items.

## Moxie after Future Sight

**Cause.** The [knockout routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L554-L565) accepts the original attacker when it remains on the field. Moxie then activates for the delayed knockout.

**Rule to confirm.** Confirm whether the Scarlet and Violet observation applies to the original attacker. The current result agrees with the Sword and Shield comparison.

In the [tests](../tests/battles/end_turn/future_sight.rs), Gyarados stays on the field.
Its Future Sight causes Snorlax to faint on turn 3. A reserve can enter the battle.
[SV entry 393](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A394:I394) reports no Moxie activation. The entry does not give the party positions.
The tests apply that result to the original attacker.

The [Sword and Shield results](https://www.smogon.com/forums/threads/sword-shield-battle-mechanics-research.3655528/page-57) distinguish the attacker from its replacement.
The [みらいよち](https://wiki.pokemonwiki.com/wiki/みらいよち) article, revision 710139, lists Moxie as active for the original attacker on the field.
Polished Crystal [changed Future Sight in 2019](https://github.com/Rangi42/polishedcrystal/commit/7232b17af22ece16e1a15e246cc802670321a08b).
The two results alone do not establish a game defect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Gyarados uses Future Sight. | Attack stays at stage 0. | Moxie raises Attack to stage +1. | [1df8af2c][game-1df8af2c] <!-- test end_turn::future_sight::player_sv_future_sight_knockout_does_not_activate_moxie --> <!-- observed 1, expected 0 --> |
| Opponent Gyarados uses Future Sight. | Attack stays at stage 0. | Moxie raises Attack to stage +1. | [1df8af2c][game-1df8af2c] <!-- test end_turn::future_sight::opponent_sv_future_sight_knockout_does_not_activate_moxie --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Gyarados uses Swift. Snorlax faints. | Moxie raises Attack to stage +1. |
| Mew uses Future Sight. Gyarados enters before the hit. | The replacement stays at stage 0. |
| Gyarados uses Future Sight. A second Gyarados enters before the hit. | The second Gyarados stays at stage 0. |

## Life Orb damage at the maximum roll

**Cause.** The [Life Orb routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4426-L4437) multiplies by 13/10 before the addition of 2. The reference formula applies the item after that addition and the damage roll. The two calculations round at different steps.

**Rule to confirm.** Confirm the intended order and rounding. For the later rule, apply the final modifier after the roll.

In [these tests](../tests/battles/damage/life_orb.rs), the two Mew are at level 50.
The applicable attack and defense stats are both 120. Move power is 40.
There is no type bonus and no critical hit.

The [standard calculation](https://wiki.pokemonwiki.com/wiki/ダメージ), revision 731294, gives 19 HP before the roll.
At 100%, multiply 19 by 5324/4096. Round the result to 25 HP.
The difference is one HP in these cases. The recoil is a separate effect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Mew uses Tackle at 100%. | 25 HP of damage. | 24 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test damage::life_orb::player_life_orb_at_full_damage_with_tackle --> <!-- observed 24, expected 25 --> |
| Player Mew uses Water Gun at 100%. | 25 HP of damage. | 24 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test damage::life_orb::player_life_orb_at_full_damage_with_water_gun --> <!-- observed 24, expected 25 --> |
| Opponent Mew uses Tackle at 100%. | 25 HP of damage. | 24 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test damage::life_orb::opponent_life_orb_at_full_damage_with_tackle --> <!-- observed 24, expected 25 --> |
| Opponent Mew uses Water Gun at 100%. | 25 HP of damage. | 24 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test damage::life_orb::opponent_life_orb_at_full_damage_with_water_gun --> <!-- observed 24, expected 25 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Life Orb at 99% | The roll gives 18 HP before the final multiplier. Both moves take 23 HP. |
| No item at 100% | Both moves take 19 HP. |
| No item at 99% | Both moves take 18 HP. |

## Magic Bounce and Spikes

**Cause.** The [reflection routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/magic_bounce.asm#L57-L82) calls [ResetTurn](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L628-L643). This routine [selects the script](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L195-L204) for Spikes. The game restores the previous move and trainer before the [command loop](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L124-L151) runs that script. Eevee uses another PP on each repeat.

**Possible correction.** Save the current script position. Run the reflected script once with the reflection flag set. Restore the saved position and end the original move before restoring the trainer.

**Local check.** On a copy of [b5bea1b3][game-b5bea1b3], this change passed all 35 Magic Bounce checks. These include the three [Growl](#magic-bounce) failures and the four [Spikes](#magic-bounce-and-spikes) failures.

In the [tests](../tests/battles/protection/magic_bounce.rs), Espeon has Magic Bounce.
Eevee uses Spikes with 3 PP. The side in the first column has Espeon.
The [ability](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/magic_bounce.asm) activates three times.
The game then reports that the move has no PP.
The same sequence occurs with [Growl](#magic-bounce).

[SV entry 310](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A311:I311) gives the rule for a hazard against Protect.
[SV entry 115](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A116:I116) gives the different result for a move that targets one Pokémon.
[SV entry 207](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A208:I208) covers the first turn of Fly.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Espeon uses Protect. | One layer on Eevee’s side only. | No layers on either side. | [1df8af2c][game-1df8af2c] <!-- test protection::magic_bounce::player_protect_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |
| Player Espeon uses Splash. | One layer on Eevee’s side only. | No layers on either side. | [1df8af2c][game-1df8af2c] <!-- test protection::magic_bounce::player_splash_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |
| Opponent Espeon uses Protect. | One layer on Eevee’s side only. | No layers on either side. | [1df8af2c][game-1df8af2c] <!-- test protection::magic_bounce::opponent_protect_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |
| Opponent Espeon uses Splash. | One layer on Eevee’s side only. | No layers on either side. | [1df8af2c][game-1df8af2c] <!-- test protection::magic_bounce::opponent_splash_still_reflects_spikes --> <!-- observed (0, 0), expected (0, 1) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Espeon uses Fly before Spikes. | Magic Bounce does not activate. One layer goes on Espeon’s side. |
| Espeon uses Protect before Growl. | No reflection occurs. Neither Attack stat changes. |
| Espeon has Synchronize and uses Protect before Spikes. | One layer goes on Espeon’s side. |

## A second Leech Seed message

**Cause.** The [Leech Seed routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/leech_seed.asm#L1-L26) sends an existing seed and a missed attack to the same message.

**Possible correction.** Send the branch for an existing seed to the move failure message. Keep the miss and immunity messages separate.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the branch for an existing seed used `PrintButItFailed`. All 6 message checks for Leech Seed passed.

In the [tests](../tests/battles/messages/leech_seed.rs), Machop has No Guard.
The first Leech Seed succeeds. The second use has the same target.
The [やどりぎのタネ](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ) article, revision 737429, distinguishes a failed move from immunity.
[SV entry 397](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A398:I398) gives the two messages.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Machop uses Leech Seed again. | `But it failed!` | `Foe Snorlax evaded the attack!` | [1df8af2c][game-1df8af2c] <!-- test messages::leech_seed::player_a_second_seed_has_the_failure_message --> <!-- observed missing message "But it failed!" in [ --> |
| Opponent Machop uses Leech Seed again. | `But it failed!` | `Snorlax evaded the attack!` | [1df8af2c][game-1df8af2c] <!-- test messages::leech_seed::opponent_a_second_seed_has_the_failure_message --> <!-- observed missing message "But it failed!" in [ --> |

| Control that passed | Expected and actual result |
| --- | --- |
| First use on Snorlax | The seed takes effect. Neither failure message appears. |
| First use on Oddish | The message identifies immunity. Oddish has no seed. |

## Transform and target selection

**Cause.** The [Transform routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/transform.asm#L1-L34) checks the target for a previous transformation. It lets Infiltrator bypass a substitute. The [player's Fly check](#ability-and-bonus-before-transform) stops before the copy because a switch changes Mew's ability.

**Rule to confirm.** For the later rules, check both members for a previous transformation. Reject a substitute even with Infiltrator.

The [Transform tests](../tests/battles/copying/transform.rs) use the generation V and later rules for a second copy.
The [へんしん article](https://wiki.pokemonwiki.com/wiki/へんしん), revision 711340, permits a second copy through generation IV.
From generation VI, [Infiltrator](https://wiki.pokemonwiki.com/wiki/すりぬけ) cannot bypass a substitute for Transform.
The [English reference](https://bulbapedia.bulbagarden.net/wiki/Infiltrator) gives the same exception.
[No Guard](https://wiki.pokemonwiki.com/wiki/ノーガード) on either side permits a hit during Fly or Dig.

Mew can [learn Transform](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L3282-L3286) and [use Skill Swap](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/base_stats/mew.asm#L21).
It takes Infiltrator from Crobat or No Guard from Machamp.
Raichu has No Guard in the Dig test.
[Game commit a6e92229](https://github.com/Rangi42/polishedcrystal/commit/a6e92229147cc3db7c81168abb892cdac9e94ad2) added the Infiltrator exception to Transform.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Crobat uses Substitute after Skill Swap. | Mew cannot copy Crobat. | Mew copies Crobat. | [1df8af2c][game-1df8af2c] <!-- test copying::transform::player_infiltrator_cannot_copy_a_target_behind_a_substitute --> <!-- observed true, expected false --> |
| Opponent. Crobat uses Substitute after Skill Swap. | Mew cannot copy Crobat. | Mew copies Crobat. | [1df8af2c][game-1df8af2c] <!-- test copying::transform::opponent_infiltrator_cannot_copy_a_target_behind_a_substitute --> <!-- observed true, expected false --> |
| Player. Mew already copied Mew. Jolteon enters. | Mew stays in the first form. | Mew copies Jolteon. | [1df8af2c][game-1df8af2c] <!-- test copying::transform::player_a_transformed_user_cannot_copy_the_replacement --> <!-- observed JOLTEON, expected MEW --> |
| Opponent. Mew already copied Mew. Jolteon enters. | Mew stays in the first form. | Mew copies Jolteon. | [1df8af2c][game-1df8af2c] <!-- test copying::transform::opponent_a_transformed_user_cannot_copy_the_replacement --> <!-- observed JOLTEON, expected MEW --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew takes Inner Focus. Crobat uses Substitute. | Mew cannot copy Crobat. |
| Crobat has no substitute after Skill Swap. | Mew copies Crobat with either ability. |
| Mew uses Transform for the first time when Jolteon enters. | Mew copies Jolteon. |
| Opponent Mew has Guts during Fly. Raichu has Static during Dig on either side. | Each copy fails. |
| Opponent Mew has No Guard. Crobat uses Fly. | Mew copies Crobat. |
| Raichu has No Guard and uses Dig. Both sides. | Ditto copies Raichu. |

## Attack items after Transform

**Cause.** The [item check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1388-L1454) reads the copied species and form. This permits the [critical hit bonus](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1267-L1281) and the [attack bonus](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4123-L4149) for a copy.

**Rule to confirm.** For the later rule, check eligibility with the original species and form. Test an eligible original holder before changing the game.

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
| Player. Mew copies Pikachu. Light Ball and Headbutt. | 22 HP of damage. | 43 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::player_light_ball_does_not_boost_headbutt_for_mew_as_pikachu --> <!-- observed 43, expected 22 --> |
| Opponent. Mew copies Pikachu. Light Ball and Headbutt. | 22 HP of damage. | 43 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::opponent_light_ball_does_not_boost_headbutt_for_mew_as_pikachu --> <!-- observed 43, expected 22 --> |
| Player. Mew copies Pikachu. Light Ball and Swift. | 19 HP of damage. | 37 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::player_light_ball_does_not_boost_swift_for_mew_as_pikachu --> <!-- observed 37, expected 19 --> |
| Opponent. Mew copies Pikachu. Light Ball and Swift. | 19 HP of damage. | 37 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::opponent_light_ball_does_not_boost_swift_for_mew_as_pikachu --> <!-- observed 37, expected 19 --> |
| Player. Mew copies Cubone. Thick Club and Headbutt. | 19 HP of damage. | 37 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::player_thick_club_does_not_boost_headbutt_for_mew_as_cubone --> <!-- observed 37, expected 19 --> |
| Opponent. Mew copies Cubone. Thick Club and Headbutt. | 19 HP of damage. | 37 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::opponent_thick_club_does_not_boost_headbutt_for_mew_as_cubone --> <!-- observed 37, expected 19 --> |
| Player. Mew copies Marowak. Thick Club and Headbutt. | 27 HP of damage. | 53 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::player_thick_club_does_not_boost_headbutt_for_mew_as_marowak --> <!-- observed 53, expected 27 --> |
| Opponent. Mew copies Marowak. Thick Club and Headbutt. | 27 HP of damage. | 53 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::opponent_thick_club_does_not_boost_headbutt_for_mew_as_marowak --> <!-- observed 53, expected 27 --> |
| Player. Mew copies Farfetch’d and holds Leek. | Normal hit. | Critical hit. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::player_leek_does_not_give_a_critical_hit_for_mew_as_farfetchd --> <!-- observed true, expected false --> |
| Opponent. Mew copies Farfetch’d and holds Leek. | Normal hit. | Critical hit. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::opponent_leek_does_not_give_a_critical_hit_for_mew_as_farfetchd --> <!-- observed true, expected false --> |
| Player. Mew copies Sirfetch’d and holds Leek. | Normal hit. | Critical hit. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::player_leek_does_not_give_a_critical_hit_for_mew_as_sirfetchd --> <!-- observed true, expected false --> |
| Opponent. Mew copies Sirfetch’d and holds Leek. | Normal hit. | Critical hit. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::opponent_leek_does_not_give_a_critical_hit_for_mew_as_sirfetchd --> <!-- observed true, expected false --> |
| Player. Mew copies Chansey and holds Lucky Punch. | Normal hit. | Critical hit. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::player_lucky_punch_does_not_give_a_critical_hit_for_mew_as_chansey --> <!-- observed true, expected false --> |
| Opponent. Mew copies Chansey and holds Lucky Punch. | Normal hit. | Critical hit. | [1df8af2c][game-1df8af2c] <!-- test copying::offense::opponent_lucky_punch_does_not_give_a_critical_hit_for_mew_as_chansey --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Pikachu holds Light Ball. | Headbutt does 43 HP of damage. Swift does 37. |
| Cubone or Marowak holds Thick Club. | Headbutt does 37 or 53 HP of damage, respectively. |
| Mew copies Cubone or Marowak and holds Thick Club. | Swift gets no damage increase. |
| Farfetch’d and Sirfetch’d hold Leek. Chansey holds Lucky Punch. | Each gets a critical hit on roll 11. |

## Quick Powder on a copy of Ditto

**Cause.** The [Speed routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L410-L417) checks the active species. Mew qualifies for Quick Powder after it copies Ditto.

**Rule to confirm.** Confirm eligibility on a cartridge. If the original species controls this item, exclude Mew after the copy.

**The sources disagree.**
The [Speed tests](../tests/battles/copying/defense_and_speed.rs) use [スピードパウダー](https://wiki.pokemonwiki.com/wiki/スピードパウダー), revision 612478.
It excludes a holder that copies Ditto.
[Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Transform_(move)#Items) uses the copied species for Quick Powder.
[Game commit b953d25d](https://github.com/Rangi42/polishedcrystal/commit/b953d25d1ee7be67b3933bf97168714c2a81b73f) changed the check to use the active species.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew holds Quick Powder and copies Ditto. | Speed stays at 128. | Speed increases to 256. | [1df8af2c][game-1df8af2c] <!-- test copying::defense_and_speed::player_quick_powder_does_not_apply_to_mew_as_ditto --> <!-- observed 256, expected 128 --> |
| Opponent. Mew holds Quick Powder and copies Ditto. | Speed stays at 128. | Speed increases to 256. | [1df8af2c][game-1df8af2c] <!-- test copying::defense_and_speed::opponent_quick_powder_does_not_apply_to_mew_as_ditto --> <!-- observed 256, expected 128 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew holds Quick Powder before it copies Ditto. | Speed does not change. |
| Ditto holds Quick Powder before it copies Mew. | Speed doubles. |
| Ditto holds Quick Powder after it copies Mew. | The bonus ends. |

## Flash Fire after a change of ability

**Cause.** The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4384-L4397) checks the Flash Fire flag and the move type. It does not check the current ability. The player's flag remains set after Mew copies Guts.

**Rule to confirm.** If a change to Guts ends the bonus, check the active ability before applying the multiplier.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the reset stopped after four bytes. After Mew copied Guts, Ember did 30 HP of damage on both sides. In the reference game, the opponent test passes because the switch clears the flag early.

The [tests](../tests/battles/copying/flash_fire.rs) start with Skill Swap.
Mew takes Flash Fire. Ember activates it. Mew then copies a second Flareon with Guts.
The second Flareon switches out. Mew uses Ember against another Mew at the maximum damage roll.

[もらいび](https://wiki.pokemonwiki.com/wiki/もらいび), revision 730491, states that the bonus ends when the user loses Flash Fire.
[Champions entry 495](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A496:I496) reports that the Flash Fire state continues after Transform.
It does not specify whether the user still had Flash Fire or give the damage after a change to Guts.
The test uses the Japanese rule for a change of ability. Confirm the intended rule for this combination.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Mew copies Guts after it activates Flash Fire. | Ember does 21 HP of damage. | Ember does 30 HP of damage. | [1df8af2c][game-1df8af2c] <!-- test copying::flash_fire::player_ember_loses_the_bonus_after_copying_guts --> <!-- observed 30, expected 21 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Player Mew copies Flash Fire after it activates Flash Fire. | Ember does 30 HP of damage. |
| Mew uses Skill Swap but receives Growl in place of Ember. | Ember does 21 HP of damage with either ability. |
| Only the target has an active Flash Fire bonus. | Mew copies the ability without the bonus. |

## Pressure on a move from Metronome

**Cause.** The [Metronome routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/metronome.asm#L30-L34) calls [ResetTurn](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L628-L643). This sets the charging flag. The [PP routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1148-L1157) then returns before it can deduct an extra PP for Pressure.

**Rule to confirm.** For the later rule, apply the extra PP cost to Metronome when the called move targets Pressure. Keep the normal cost for a move that targets only the user.

The [Metronome tests](../tests/battles/copying/metronome.rs) start with 4 PP.
[プレッシャー](https://wiki.pokemonwiki.com/wiki/プレッシャー), revision 718665, distinguishes two rules.
In generation III and generations V and later, a move that hits a Pressure target costs an extra PP.
In generation IV, a move such as Metronome that first targets the user has no extra cost.
The test uses the later rule. The reference game gives the generation IV result.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Metronome calls Tackle against Mewtwo with Pressure. | 2 PP remain. | 3 PP remain. | [1df8af2c][game-1df8af2c] <!-- test copying::metronome::player_called_tackle_spends_an_extra_pp_against_pressure --> <!-- observed 3, expected 2 --> |
| Opponent. Metronome calls Tackle against Mewtwo with Pressure. | 2 PP remain. | 3 PP remain. | [1df8af2c][game-1df8af2c] <!-- test copying::metronome::opponent_called_tackle_spends_an_extra_pp_against_pressure --> <!-- observed 3, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mewtwo has Insomnia. Metronome calls Tackle. | 3 PP remain. |
| Metronome calls Defense Curl against Pressure or Insomnia. | 3 PP remain. |
| Metronome rejects Struggle and Metronome before it calls Defense Curl. | 3 PP remain in battle and in the party. |

## Sketch after Metronome

**Cause.** [Metronome](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/metronome.asm#L1-L4) clears the [move records](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6234-L6244). The [text routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/used_move_text.asm#L22-L40) skips a called move. [Sketch](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sketch.asm#L22-L38) then reads an empty record.

**Possible correction.** Preserve Metronome as the selected move for Sketch. Keep a separate record for the called move if other effects require it.

The [Sketch tests](../tests/battles/copying/sketch.rs) check which move Smeargle learns.
Jolteon acts first. Swords Dance increases its Attack by two stages in both cases.
[スケッチ](https://wiki.pokemonwiki.com/wiki/スケッチ), revision 719064, specifies the selected move from generation IV.
[Generation II](https://bulbapedia.bulbagarden.net/wiki/Sketch_(move)#Generation_II) uses the called move.
The reference game gives neither result.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Metronome calls Swords Dance before Sketch. | Smeargle learns Metronome. | Smeargle keeps Sketch. | [1df8af2c][game-1df8af2c] <!-- test copying::sketch::player_copies_metronome_instead_of_the_called_move --> <!-- observed SKETCH, expected METRONOME --> |
| Opponent. Metronome calls Swords Dance before Sketch. | Smeargle learns Metronome. | Smeargle keeps Sketch. | [1df8af2c][game-1df8af2c] <!-- test copying::sketch::opponent_copies_metronome_instead_of_the_called_move --> <!-- observed SKETCH, expected METRONOME --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Jolteon selects Swords Dance directly. | Smeargle learns Swords Dance. |
| Jolteon selects Growl with 1 PP. | Smeargle learns Growl with 40 PP. |

### Separate build for the copy tests

A separate build started with [game 8d20fd09][game-8d20fd09].
It kept the selected move in the record for Sketch.
It applied Pressure to a called attack and checked the current ability before it applied the Flash Fire bonus.
It also applied the [Transform checks](#transform-and-target-selection) and [item restrictions](#attack-items-after-transform) from the other comparisons.
All 352 [copy tests](mechanics.md#moves-and-abilities-that-copy-a-target) passed on this build.
This result applies only to the conditions in these tests.
It does not determine which generation the game should use.

## Reversal with more than 255 HP

**Cause.** The [Reversal calculation](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4632-L4698) divides both numbers by four when maximum HP exceeds 255. It discards part of the divisor. The effective maximum is 324 HP for Snorlax or 520 HP for Blissey.

**Possible correction.** Use the full maximum HP in the division. Discard the fraction only after division.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the calculation used the full divisor. All 94 Reversal checks passed. This includes the values on both sides of each power limit.

The [tests](../tests/battles/power/reversal.rs) use Squirtle as the target.
[Reversal has no random damage variation](https://github.com/Rangi42/polishedcrystal/commit/c6825f63939afebce2cecfe15c21b8d77f540b1d). The attack is not a critical hit.
[きしかいせい](https://wiki.pokemonwiki.com/wiki/きしかいせい), revision 685835, gives the power for each HP range.
Multiply the current HP by 48. Divide by the maximum HP. Discard the fraction.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Snorlax has 115 of 325 HP. | Power 80. Damage 54 HP. | Power 40. Damage 28 HP. | [1df8af2c][game-1df8af2c] <!-- test power::reversal::player_power_80_at_115_of_325_hp --> <!-- observed 28, expected 54 --> |
| Opponent. Snorlax has 115 of 325 HP. | Power 80. Damage 54 HP. | Power 40. Damage 28 HP. | [1df8af2c][game-1df8af2c] <!-- test power::reversal::opponent_power_80_at_115_of_325_hp --> <!-- observed 28, expected 54 --> |
| Player. Snorlax has 223 of 325 HP. | Power 40. Damage 28 HP. | Power 20. Damage 15 HP. | [1df8af2c][game-1df8af2c] <!-- test power::reversal::player_power_40_at_223_of_325_hp --> <!-- observed 15, expected 28 --> |
| Opponent. Snorlax has 223 of 325 HP. | Power 40. Damage 28 HP. | Power 20. Damage 15 HP. | [1df8af2c][game-1df8af2c] <!-- test power::reversal::opponent_power_40_at_223_of_325_hp --> <!-- observed 15, expected 28 --> |
| Player. Blissey has 358 of 522 HP. | Power 40. Damage 9 HP. | Power 20. Damage 5 HP. | [1df8af2c][game-1df8af2c] <!-- test power::reversal::player_power_40_at_358_of_522_hp --> <!-- observed 5, expected 9 --> |
| Opponent. Blissey has 358 of 522 HP. | Power 40. Damage 9 HP. | Power 20. Damage 5 HP. | [1df8af2c][game-1df8af2c] <!-- test power::reversal::opponent_power_40_at_358_of_522_hp --> <!-- observed 5, expected 9 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Snorlax has 114 or 116 of 325 HP. | Damage is 54 HP at 114 HP and 28 HP at 116 HP. |
| Snorlax has 222 or 224 of 325 HP. | Damage is 28 HP at 222 HP and 15 HP at 224 HP. |
| Blissey has 357 or 359 of 522 HP. | Damage is 9 HP at 357 HP and 5 HP at 359 HP. |
| Raichu has 97 maximum HP. Snorlax has 316 maximum HP. | Each power change occurs at the specified HP on both sides. |

## Hidden Power after Transform

**Cause.** [Transform](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/transform.asm#L76-L88) copies the target's DVs into the active record. [Hidden Power](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/hidden_power.asm#L1-L12) reads that record when it selects a type.

**Possible correction.** Read the original user's DVs for Hidden Power after Transform. Keep the game's type table.

The [tests](../tests/battles/power/hidden_power.rs) give one Mew six even DVs and the other Mew six odd DVs.
The first Mew uses Transform. Then it uses Hidden Power.
[めざめるパワー](https://wiki.pokemonwiki.com/wiki/めざめるパワー), revision 690534, specifies the original values of the user after Transform.
The [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/hidden_power.asm) permits Fairy in the non-Faithful build.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. The user has even DVs before Transform. | Fighting | Fairy | [1df8af2c][game-1df8af2c] <!-- test power::hidden_power::player_even_dvs_keep_the_fighting_type_after_transform --> <!-- observed FAIRY, expected FIGHTING --> |
| Opponent. The user has even DVs before Transform. | Fighting | Fairy | [1df8af2c][game-1df8af2c] <!-- test power::hidden_power::opponent_even_dvs_keep_the_fighting_type_after_transform --> <!-- observed FAIRY, expected FIGHTING --> |
| Player. The user has odd DVs before Transform. | Fairy | Fighting | [1df8af2c][game-1df8af2c] <!-- test power::hidden_power::player_odd_dvs_keep_the_fairy_type_after_transform --> <!-- observed FIGHTING, expected FAIRY --> |
| Opponent. The user has odd DVs before Transform. | Fairy | Fighting | [1df8af2c][game-1df8af2c] <!-- test power::hidden_power::opponent_odd_dvs_keep_the_fairy_type_after_transform --> <!-- observed FIGHTING, expected FAIRY --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The user has even DVs and uses Defense Curl first. | Hidden Power has the Fighting type. |
| The user has odd DVs and uses Defense Curl first. | Hidden Power has the Fairy type. |
| The user keeps its own DVs. | All 64 combinations of even and odd DVs give the specified type on each side. |

## Pay Day against a substitute

**Cause.** [Pay Day](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/pay_day.asm#L1-L12) checks for a substitute after damage. The last hit can clear the flag before the coin check.

**Possible correction.** Use the [hit record](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1374-L1381) to identify the recipient. Add no coins if the substitute took the hit.

**Local check.** On a copy of [b9f0bc5b][game-b9f0bc5b], the game checked the hit record before it added coins. All 48 coin tests passed. Infiltrator still allowed payment for a direct hit.

The [tests](../tests/battles/pay_day/coins.rs) check the coin total immediately after the attack.
The [game change](https://github.com/Rangi42/polishedcrystal/commit/d8e0747cd9a32d09cf0d4f099eeb37ff5ea9054e) prevents coins when the hit goes to a substitute.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Level 100 Mew breaks the substitute of Jolteon. | ¥0 | ¥500 | [1df8af2c][game-1df8af2c] <!-- test pay_day::coins::player_breaking_a_substitute_gives_no_coins --> <!-- observed 500, expected 0 --> |
| Opponent. Level 100 Mew breaks the substitute of Jolteon. | ¥0 | ¥500 | [1df8af2c][game-1df8af2c] <!-- test pay_day::coins::opponent_breaking_a_substitute_gives_no_coins --> <!-- observed 500, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Level 30 Mew hits the substitute. It stays in place. | The coin total is ¥0. |
| Level 30 Crobat has Inner Focus and hits the substitute. | The coin total is ¥0. |
| Level 30 Crobat has Infiltrator and hits Jolteon directly. | The coin total is ¥150. |

## Pay Day after capture and in the Battle Tower

**Cause.** The [payment routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8144-L8185) checks only the low four result bits. It misses the [capture flag](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/item_effects.asm#L254-L255). The [Tower check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2236-L2251) leaves the coin total available for payment.

**Rule to confirm.** To use the later rules, skip payment after a capture and in the Battle Tower. Confirm each exception separately.

These two [tests](../tests/battles/pay_day/wallet.rs) compare the game with later versions.
They do not establish a defect in Polished Crystal.
[ネコにこばん](https://wiki.pokemonwiki.com/wiki/ネコにこばん), revision 695179, excludes the Battle Tower and a capture from payment.
Generation II permits payment after a capture.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Use Pay Day. Then catch the target with a Master Ball. | No money added. | The player gets ¥150. | [1df8af2c][game-1df8af2c] <!-- test pay_day::wallet::a_capture_gives_no_payment --> <!-- observed 150, expected 0 --> |
| Use Pay Day to win in the Battle Tower. | No money added. | The player gets ¥150. | [1df8af2c][game-1df8af2c] <!-- test pay_day::wallet::the_battle_tower_pays_no_coins_for_pay_day --> <!-- observed 150, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Tackle before a capture or to win in the Battle Tower. | The player gets ¥0. |
| Use Pay Day and then escape, use Roar, lose or give up. | The player gets ¥0. |
| Win a wild battle with Pay Day. | The player gets ¥150. The message shows ¥150. |
| Use an Amulet Coin in the same wild battle. | The player gets ¥300. The message shows ¥300. |
| Win a standard trainer battle with Pay Day. | The player gets the prize and ¥150. |

## Levitate at the start of a link battle

**Cause.** The [opponent entry routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3011-L3015) calls the [reset routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) when the leads enter. On the clock source, the fifth write changes the local ability. The first check detects the change before either side sends a move.

**Possible correction.** Apply the [switch correction](#a-switch-changes-the-other-side). Check both records before turn 1.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the reset stopped after four bytes. All eight [link entry tests](../tests/battles/link/entry.rs) passed.

**Later build.** Both tests in the table passed on [cc0884a9](https://github.com/Rangi42/polishedcrystal/commit/cc0884a9ead5f7fc5a8ebb0f822b78097698342a).
This build includes the [change to the reset routine](https://github.com/Rangi42/polishedcrystal/commit/f8f0556e752fa11f42842ba6f09368f2963ff30f).
The local Koffing kept Levitate. Earthquake did no damage on either console.

The player supplies the clock. The opponent receives the clock. Each console has a copy of Koffing.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player Koffing. Onix uses Earthquake. | Both consoles show 115 HP. | The player console shows 91 HP. The opponent console shows 115 HP. | [1df8af2c][game-1df8af2c] <!-- test link::entry::levitate_stops_earthquake_on_both_consoles::player --> <!-- observed 91, expected 115 --> |
| Player Koffing. Read the local ability before turn 1. | Koffing has Levitate. | Koffing has Suction Cups. | [1df8af2c][game-1df8af2c] <!-- test link::entry::local_koffing_starts_with_levitate::player --> <!-- observed SUCTION_CUPS, expected LEVITATE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The opponent starts with Koffing and Levitate. | Both consoles keep Levitate and 115 HP. |
| Koffing has Stench. Both clock roles. | Earthquake removes the same HP on both consoles. |

## Ability records on the two consoles

**Cause.** The [fifth write](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) reaches [the local ability](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/ram/wram0.asm#L358-L372). Each console processes its own team as the player. The send order can leave one console with a different ability for the same member.

**Possible correction.** Apply the [switch correction](#a-switch-changes-the-other-side). Verify both copies after entry and after each replacement.

**Local check.** I used a copy of [3298be93][game-3298be93]. All 29 checks passed on the copy with only the two instructions removed. The comparison used the existing link protocol.

**Later build.** On [cc0884a9][game-cc0884a9], all 29 tests in this table passed.
The two consoles agreed on the ability for the same member.

The first word in a row gives the side in the test. The name after `Read` identifies the member with different records.
The [record comparison](../src/link.rs) checks both abilities before the full records. The difference here is in the ability. A failure at this step gives no evidence of an incorrect score, move, or item.
See the tests for [turns](../tests/battles/link/turns.rs), [switches](../tests/battles/link/switches.rs), and [results](../tests/battles/link/results.rs).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Opponent. One knockout. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::results::a_single_knockout_records_a_loss::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. No knockout. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::results::an_unfinished_battle_has_no_score::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. One forfeit. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::results::one_forfeit_gives_a_loss::opponent --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Player. One forfeit. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::results::one_forfeit_gives_a_loss::player --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Opponent. Two forfeits. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::results::simultaneous_forfeits_give_a_draw::opponent --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Player. Two forfeits. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::results::simultaneous_forfeits_give_a_draw::player --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Player. Tackle without a knockout. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::results::tackle_keeps_both_members_in_battle::player --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. Send the first reserve. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::switches::a_faint_selects_the_first_live_reserve::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Player. Send the first reserve. Read the opponent's Raichu. | Both consoles show Static. | Player console has Static. Opponent console has no ability. | [1df8af2c][game-1df8af2c] <!-- test link::switches::a_faint_selects_the_first_live_reserve::player --> <!-- observed STATIC, expected NO_ABILITY --> |
| Opponent. Send the third member. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::switches::a_faint_sends_the_selected_third_slot::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Player. Send the third member. Read the opponent's Raichu. | Both consoles show Static. | Player console has Static. Opponent console has no ability. | [1df8af2c][game-1df8af2c] <!-- test link::switches::a_faint_sends_the_selected_third_slot::player --> <!-- observed STATIC, expected NO_ABILITY --> |
| Opponent. One switch. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::switches::a_single_switch_keeps_the_other_lead::opponent --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Player. One switch. Read the opponent's Bulbasaur. | Both consoles show Overgrow. | Player console has Overgrow. Opponent console has Immunity. | [1df8af2c][game-1df8af2c] <!-- test link::switches::a_single_switch_keeps_the_other_lead::player --> <!-- observed OVERGROW, expected IMMUNITY --> |
| Opponent. The lead survives. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::switches::a_surviving_lead_needs_no_second_exchange::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Player. Reply to Tackle. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::switches::tackle_keeps_the_lead_for_the_reply::player --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. Two switches to different slots. Read the opponent's Eevee. | Both consoles show Run Away. | Player console has Run Away. Opponent console has Battle Armor. | [1df8af2c][game-1df8af2c] <!-- test link::switches::two_switches_can_select_different_slots::opponent --> <!-- observed RUN_AWAY, expected BATTLE_ARMOR --> |
| Player. Two switches to different slots. Read the opponent's Sandshrew. | Both consoles show Sand Veil. | Player console has Sand Veil. Opponent console has no ability. | [1df8af2c][game-1df8af2c] <!-- test link::switches::two_switches_can_select_different_slots::player --> <!-- observed SAND_VEIL, expected NO_ABILITY --> |
| Opponent. Lum Berry after paralysis. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::a_lum_berry_cures_paralysis_in_each_view::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Player. Second turn of Dig. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::dig_continues_across_the_next_exchange::player --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. Paralysis without a Berry. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::paralysis_remains_without_a_berry::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Player. Protect against the other trainer. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::protect_blocks_the_remote_attack::player --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. Quick Attack against a faster member. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::quick_attack_precedes_the_faster_member::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Player. Splash against an attack. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::splash_allows_the_remote_attack::player --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. Splash without a hit. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::turns::splash_does_not_add_a_hit_to_either_view::opponent --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Player. Splash without a hit. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::turns::splash_does_not_add_a_hit_to_either_view::player --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Player. Select a move after Splash. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::splash_permits_a_new_choice::player --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. Tackle after the faster move. Read the player's Raichu. | Both consoles show Static. | Player console has no ability. Opponent console has Static. | [1df8af2c][game-1df8af2c] <!-- test link::turns::tackle_follows_the_faster_member::opponent --> <!-- observed NO_ABILITY, expected STATIC --> |
| Opponent. HP after Tackle. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::turns::tackle_removes_the_same_hp_on_both_consoles::opponent --> <!-- observed SUCTION_CUPS, expected TORRENT --> |
| Player. HP after Tackle. Read the player's Squirtle. | Both consoles show Torrent. | Player console has Suction Cups. Opponent console has Torrent. | [1df8af2c][game-1df8af2c] <!-- test link::turns::tackle_removes_the_same_hp_on_both_consoles::player --> <!-- observed SUCTION_CUPS, expected TORRENT --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The opponent sends Koffing with Levitate at the start. | Both consoles have the correct ability. |
| Switch to each reserve slot from 2 to 6. | The other console receives the selected slot and species. |

## Link knockouts with damage from an ability

**Cause.** The [extra write at entry](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L3026-L3043) changes the player's ability. The first console does not apply Aftermath, Iron Barbs, or Liquid Ooze. The [knockout tests](../tests/battles/link/simultaneous.rs) compare both HP values before the outcome.

**Possible correction.** Apply the [switch correction](#a-switch-changes-the-other-side). Repeat the [result checks](#link-results-after-two-final-knockouts) after both HP values reach zero.

**Local check.** I used a copy of [3298be93][game-3298be93]. All six checks then reached the outcome. The three wins passed. The three losses still gave a draw.

**Later build.** On [cc0884a9][game-cc0884a9], both HP values reached zero in all six tests.
The player console recorded all three wins. The other console must record a loss for each ability.
It recorded a draw for Aftermath, Iron Barbs, and Liquid Ooze.
The HP differences in the table apply to [1df8af2c][game-1df8af2c].

The player supplies the clock and owns the target. The opponent owns Raichu. The two tests for each ability check the result for a different trainer.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player result. Quick Attack on Electrode with Aftermath. | Both HP values reach 0. The player wins. | The target has 0 HP. Raichu has 1 HP. The test stops here. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::aftermath_second_faint_is_a_win::player --> <!-- observed (0, 1), expected (0, 0) --> |
| Player result. Tackle on Alolan Sandslash with Iron Barbs. | Both HP values reach 0. The player wins. | The target has 0 HP. Raichu has 1 HP. The test stops here. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::iron_barbs_second_faint_is_a_win::player --> <!-- observed (0, 1), expected (0, 0) --> |
| Player result. Absorb on Tentacool with Liquid Ooze. | Both HP values reach 0. The player wins. | The target has 0 HP. Raichu has 2 HP. The test stops here. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::liquid_ooze_second_faint_is_a_win::player --> <!-- observed (0, 2), expected (0, 0) --> |
| Opponent result. Quick Attack on Electrode with Aftermath. | Both HP values reach 0. The opponent loses. | The target has 0 HP. Raichu has 1 HP. The test stops here. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_aftermath_first_faint_is_a_loss --> <!-- observed (0, 1), expected (0, 0) --> |
| Opponent result. Tackle on Alolan Sandslash with Iron Barbs. | Both HP values reach 0. The opponent loses. | The target has 0 HP. Raichu has 1 HP. The test stops here. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_iron_barbs_first_faint_is_a_loss --> <!-- observed (0, 1), expected (0, 0) --> |
| Opponent result. Absorb on Tentacool with Liquid Ooze. | Both HP values reach 0. The opponent loses. | The target has 0 HP. Raichu has 2 HP. The test stops here. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_liquid_ooze_first_faint_is_a_loss --> <!-- observed (0, 2), expected (0, 0) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Reverse the clock roles. Check the win for the target's trainer. | Both HP values reach 0. The target's trainer wins. |

## Link results after two final knockouts

**Cause.** The [first check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L777-L841) selects the winner by knockout order. The [losing console](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2631-L2646) then tests the other party again. When both parties are empty, it replaces the loss with a draw. The [result screen](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8196-L8233) saves that draw.

**Possible correction.** Preserve the outcome from the first check for these knockouts. Keep the draw rule for a simultaneous forfeit.

**Local check.** I used a copy of [3298be93][game-3298be93]. The [switch correction](#a-switch-changes-the-other-side) restored the three missing knockouts. All 24 loss, message, and record checks then reproduced the earlier draw.

**Later build.** On [cc0884a9][game-cc0884a9], all 21 tests below still gave the results in the table.
The [three losses after ability damage](#link-knockouts-with-damage-from-an-ability) also became draws.
Across these 24 checks, 18 outcomes, two messages, and four saved records showed a draw.
Each check required a loss.

Each trainer has only one Pokémon. Both Pokémon faint in the same turn.
The console at the start of each row must record a loss. The other console must record a win.
Player supplies the clock. Opponent receives the clock.
The [link battle rules](mechanics.md#link-battles) give the order for each cause.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Raichu uses Explosion. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_explosion_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu uses Explosion. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_explosion_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu uses Destiny Bond. Tackle knocks it out. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_destiny_bond_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu uses Destiny Bond. Tackle knocks it out. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_destiny_bond_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Double-Edge knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_double_edge_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Double-Edge knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_double_edge_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Tackle knocks out Snorlax before Life Orb knocks out Raichu. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_life_orb_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Tackle knocks out Snorlax before Life Orb knocks out Raichu. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_life_orb_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Struggle knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_struggle_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Struggle knocks out Snorlax before recoil knocks out Raichu. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_struggle_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu hits a Rocky Helmet holder with Tackle. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_rocky_helmet_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Opponent. Raichu hits a Rocky Helmet holder with Tackle. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_rocky_helmet_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu hits Alolan Sandslash with Tackle. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_iron_barbs_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu knocks out Electrode with Quick Attack. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_aftermath_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Raichu drains Tentacool with Absorb. | Loss. | Draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_liquid_ooze_first_faint_is_a_loss --> <!-- observed Draw, expected Lost --> |
| Player. Explosion message. | Lost against PB! | Tied against PB! | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_explosion_shows_a_loss_for_the_user --> <!-- observed "Tied against PB!", expected "Lost against PB!" --> |
| Opponent. Explosion message. | Lost against PA! | Tied against PA! | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_explosion_shows_a_loss_for_the_user --> <!-- observed "Tied against PA!", expected "Lost against PA!" --> |
| Player. Total score after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_explosion_adds_one_loss_to_the_total --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |
| Opponent. Total score after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_explosion_adds_one_loss_to_the_total --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |
| Player. Record against the other trainer after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::player_explosion_adds_one_loss_against_this_trainer --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |
| Opponent. Record against the other trainer after Explosion. | 0 wins, 1 loss, 0 draws. | 0 wins, 0 losses, 1 draw. | [1df8af2c][game-1df8af2c] <!-- test link::simultaneous::opponent_explosion_adds_one_loss_against_this_trainer --> <!-- observed LinkScore { wins: 0, losses: 0, draws: 1 }, expected LinkScore { wins: 0, losses: 1, draws: 0 } --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The 15 cases that reach the result check. | The other console records a win. |
| Explosion. The other trainer wins. | The message names the trainer who lost. The total and the trainer record each show one win. |
| Explosion. The target survives. | The user loses. |
| Tackle. Only the target faints. | The target loses. The attacker wins. |

The Explosion tests check the message, the total and the score for the other trainer separately.

In a separate local build of [8d20fd09][game-8d20fd09], I removed the second check.
All 48 tests in `link::simultaneous` passed on that build.

## Trade summaries with unequal party sizes

**Cause.** The [party reader](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pc/bills_pc.asm#L1291-L1325) uses the local party count for both parties.
The [summary menu](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/mon_menu.asm#L937-L953) sets bit 7 of register B for the other party.
`GetStorageBoxMon` clears this bit in register A with `and $7f`.
At `.read_party`, `and a` always gives zero.
The game rejects a valid slot in a longer party. It can also read an empty slot in a shorter party.
The [Down button](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pc/bills_pc.asm#L1258-L1289) uses the same check.

**Possible correction.** In `GetStorageBoxMon.read_party`, replace `and a` with `bit 7, b`.
Keep `jr z, .got_partycount`. This selects `wPartyCount` for the local party and `wOTPartyCount` for the other party.

**Local check.** The same six [summary tests](../tests/battles/link/trade/summary.rs) failed on [1df8af2c][game-1df8af2c] and [cc0884a9][game-cc0884a9] with `vibe-emu-core` 0.1.0 and 1.0.0.
With only the change above on a copy of [cc0884a9][game-cc0884a9], all 18 summary tests passed with both emulator versions.
With `PC_OPENING_CACHE=0` and `PC_BATCH_HALT=0`, the six tests failed on [1df8af2c][game-1df8af2c] and passed on the corrected copy.
The wider check on the corrected copy used version 0.1.0 with the opening cache off.
All 120 trade tests, 28 Cable Club tests, and seven link diagnostic tests passed.

Use `cargo battle link::trade::summary:: -- --include-ignored` for the failures and controls.
Use `cargo regressions link::trade::summary::` for the six failures.

**Manual check.**

1. Enter the Trade Center with Eevee only. Give the other trainer Pikachu and Abra in that order.
2. Before you open a different summary, select Abra in the other party. Press A. Check for error 002.
3. Start a new session with the same parties. Open the summary of Pikachu. Press B. Select Abra and press A.
4. Read the name. Press B. Check for error 008.
5. In a new session, open the summary of Pikachu and press Down. Check for Abra.

For the last test in the table, use the console with Pikachu and Abra.
Open the summary of the other trainer's Eevee and press Down.

Open `trade-summary.png` to check the name if the game displayed a summary.
At a crash, `failure.png` can still show the party list.
Open `settled.png` on the affected console to read the error code.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The first trainer selects Abra in slot 2 of the longer party. | The screen shows Abra. | The game stops with error 002. The divisor is zero. | [1df8af2c][game-1df8af2c] <!-- test link::trade::summary::the_second_partner_slot_opens_with_a_shorter_local_party::player --> <!-- observed game crash in link trade, code 2 --> |
| The second trainer selects Abra in slot 2 of the longer party. | The screen shows Abra. | The game stops with error 002. The divisor is zero. | [1df8af2c][game-1df8af2c] <!-- test link::trade::summary::the_second_partner_slot_opens_with_a_shorter_local_party::opponent --> <!-- observed game crash in link trade, code 2 --> |
| The first trainer selects an Egg in slot 2 of the longer party. | The screen shows the Egg. | The game stops with error 002. The divisor is zero. | [1df8af2c][game-1df8af2c] <!-- test link::trade::summary::a_partner_egg_beyond_the_local_party_can_open --> <!-- observed game crash in link trade, code 2 --> |
| Open the summary of Pikachu in slot 1. Close it. Select Abra in slot 2. | The screen shows Abra. The trainer can return to the party list. | The screen shows Pikachu again. The game stops with error 008 when the trainer closes the summary. The checksum is incorrect. | [1df8af2c][game-1df8af2c] <!-- test link::trade::summary::the_second_partner_summary_replaces_the_previous_member --> <!-- observed game crash in link trade, code 8 --> |
| Press Down on Pikachu in slot 1 of the longer party. | The screen changes to Abra in slot 2. | The screen continues to show Pikachu. | [1df8af2c][game-1df8af2c] <!-- test link::trade::summary::down_can_reach_a_partner_slot_above_the_local_count --> <!-- observed PIKACHU, expected ABRA --> |
| Press Down on Eevee in slot 1 of the shorter party. | The screen continues to show Eevee. There is no second slot. | The game reads an empty slot. It stops with error 002. The divisor is zero. | [1df8af2c][game-1df8af2c] <!-- test link::trade::summary::down_cannot_pass_the_last_slot_of_a_shorter_partner_party --> <!-- observed game crash in link trade, code 2 --> |

| Control | Result |
| --- | --- |
| Open slot 1 of the longer party. | Each trainer can see the correct member. |
| Use two parties with two members each. | Slot 2 opens for an ordinary member and for an Egg. |
| Press Down on the first local summary when the local party is longer. | The screen changes to the next local member. |

## Everstone and the evolution method

**Cause.** The game checks Everstone for [stats and trades](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L125-L158), [friendship](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L192-L207), and [level](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L353-L362). The [party check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L244-L280) and the [location, move, and critical hit checks](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L305-L351) bypass it.

**Possible correction.** Check Everstone before all four affected methods. Keep the separate rules for items that the player uses directly.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the party, location, move, and critical hit checks called `IsMonHoldingEverstone` before evolution. All 24 Everstone tests passed. This includes the eight failures below.

Each member holds Everstone before the battle.
The [item description](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/descriptions.asm#L696-L698) says that the item prevents evolution.
The [tests by method](mechanics.md#everstone) compare the holder with a member that holds a different item.
The tests examine the party when the selected evolution check occurs.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| During battle. Galarian Farfetch'd makes three critical hits. | The holder stays Farfetch'd. | The holder evolves into Sirfetch'd. | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_hits::everstone_prevents_evolution_during_battle_after_three_critical_hits --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| After battle. Galarian Farfetch'd makes three critical hits. | The holder stays Farfetch'd. | The holder evolves into Sirfetch'd. | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_hits::everstone_prevents_evolution_after_three_critical_hits --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| During battle. Aipom knows Double Slap. | The holder stays Aipom. | The holder evolves into Ambipom. | [1df8af2c][game-1df8af2c] <!-- test evolution::everstone::everstone_blocks_known_move_evolution_during_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| After battle. Aipom knows Double Slap. | The holder stays Aipom. | The holder evolves into Ambipom. | [1df8af2c][game-1df8af2c] <!-- test evolution::everstone::everstone_blocks_known_move_evolution_after_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| During battle. Eevee gains a level in Ice Path. | The holder stays Eevee. | The holder evolves into Glaceon. | [1df8af2c][game-1df8af2c] <!-- test evolution::everstone::everstone_blocks_location_evolution_during_battle --> <!-- observed GLACEON, expected EEVEE --> |
| After battle. Eevee gains a level in Ice Path. | The holder stays Eevee. | The holder evolves into Glaceon. | [1df8af2c][game-1df8af2c] <!-- test evolution::everstone::everstone_blocks_location_evolution_after_battle --> <!-- observed GLACEON, expected EEVEE --> |
| During battle. Mantyke has Remoraid in its party. | The holder stays Mantyke. | The holder evolves into Mantine. | [1df8af2c][game-1df8af2c] <!-- test evolution::everstone::everstone_blocks_party_evolution_during_battle --> <!-- observed MANTINE, expected MANTYKE --> |
| After battle. Mantyke has Remoraid in its party. | The holder stays Mantyke. | The holder evolves into Mantine. | [1df8af2c][game-1df8af2c] <!-- test evolution::everstone::everstone_blocks_party_evolution_after_battle --> <!-- observed MANTINE, expected MANTYKE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Bulbasaur at level 16, Pichu at 200 friendship points and Tyrogue at level 20. Both settings. | Everstone prevents evolution. Leftovers permits evolution. |
| Aipom, Eevee and Mantyke with Leftovers. Both settings. | The members evolve into Ambipom, Glaceon and Mantine. |
| Galarian Farfetch'd with Leek. After battle. | The holder evolves into Sirfetch'd. It keeps Leek. |
| Galarian Farfetch'd with Everstone. Item check after battle. | The holder keeps Everstone. The species check fails separately. |

## Farfetch'd at zero HP

**Cause.** The [critical hit method](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L337-L351) reads the hit count without checking HP. The [stat update](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L452-L483) adds the increase in maximum HP to zero.

**Possible correction.** Check that HP exceeds zero before this evolution. Repeat the test after Revive.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the critical hit method checked both bytes of the current HP. Farfetch'd stayed at 0 HP without evolving. All 41 tests for critical hits and evolution passed. This includes the tests after Revive.

Galarian Farfetch'd makes three critical hits.
Dragon Rage removes its last 40 HP.
Raichu enters the battle and wins.
The test checks that Farfetch'd still has zero HP before `finish`.
The [critical hit rule](mechanics.md#critical-hits-and-evolution) requires a surviving member at the end of the battle.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Species after victory. | Farfetch'd. | Sirfetch'd. | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_hits::a_fainted_farfetchd_cannot_evolve_at_zero_hp --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| HP after victory. | 0 HP. | 6 HP. | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_hits::a_fainted_member_stays_at_zero_hp_after_three_critical_hits --> <!-- observed 6, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Dragon Rage removes 40 of 41 HP. Three critical hits. | The survivor evolves into Sirfetch'd. Its HP increases from 1 to 7. |
| Dragon Rage removes the last 40 HP. Two critical hits. | The fainted member keeps zero HP. |
| Dragon Rage removes 40 of 41 HP. Two critical hits. | The survivor keeps 1 HP. |

## Three critical hits without a level

**Cause.** The [critical hit routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2957-L2979) sets the evolution flag for every party member that scores at least three critical hits. It omits the species and form checks.

**Possible correction.** Set this flag on the third critical hit only for Galarian Farfetch'd. Keep level increases as a separate trigger.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], only the third critical hit by Galarian Farfetch'd set this flag. The game also cleared the request as described [below](#a-level-on-the-third-critical-hit). All 70 tests for this trigger passed.

Only [Galarian Farfetch'd](https://wiki.pokemonwiki.com/wiki/カモネギ) can use this method in the [test group](../tests/battles/evolution/critical_trigger.rs).
Each of the other eight species must gain a level.
Each test checks the level before and after the end of the battle.
The first column gives the selected evolution option.
The failure occurs at the end of the battle with either option.

See the [evolution rules](mechanics.md#evolution-during-and-after-battle) for the other requirements.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| During battle. Bulbasaur. Level 30. | Bulbasaur | Ivysaur | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::bulbasaur_needs_a_level_with_evolution_during_battle --> <!-- observed IVYSAUR, expected BULBASAUR --> |
| After battle. Bulbasaur. Level 30. | Bulbasaur | Ivysaur | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::bulbasaur_needs_a_level_with_evolution_after_battle --> <!-- observed IVYSAUR, expected BULBASAUR --> |
| During battle. Tyrogue. Equal Attack and Defense. | Tyrogue | Hitmontop | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::tyrogue_needs_a_level_with_evolution_during_battle --> <!-- observed HITMONTOP, expected TYROGUE --> |
| After battle. Tyrogue. Equal Attack and Defense. | Tyrogue | Hitmontop | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::tyrogue_needs_a_level_with_evolution_after_battle --> <!-- observed HITMONTOP, expected TYROGUE --> |
| During battle. Pichu. Friendship 200. | Pichu | Pikachu | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::pichu_needs_a_level_with_evolution_during_battle --> <!-- observed PIKACHU, expected PICHU --> |
| After battle. Pichu. Friendship 200. | Pichu | Pikachu | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::pichu_needs_a_level_with_evolution_after_battle --> <!-- observed PIKACHU, expected PICHU --> |
| During battle. Aipom. It knows Double Slap. | Aipom | Ambipom | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::aipom_needs_a_level_with_evolution_during_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| After battle. Aipom. It knows Double Slap. | Aipom | Ambipom | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::aipom_needs_a_level_with_evolution_after_battle --> <!-- observed AMBIPOM, expected AIPOM --> |
| During battle. Eevee. In Ice Path. | Eevee | Glaceon | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::eevee_needs_a_level_with_evolution_during_battle --> <!-- observed GLACEON, expected EEVEE --> |
| After battle. Eevee. In Ice Path. | Eevee | Glaceon | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::eevee_needs_a_level_with_evolution_after_battle --> <!-- observed GLACEON, expected EEVEE --> |
| During battle. Mantyke. Remoraid is in the party. | Mantyke | Mantine | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::mantyke_needs_a_level_with_evolution_during_battle --> <!-- observed MANTINE, expected MANTYKE --> |
| After battle. Mantyke. Remoraid is in the party. | Mantyke | Mantine | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::mantyke_needs_a_level_with_evolution_after_battle --> <!-- observed MANTINE, expected MANTYKE --> |
| During battle. Onix. It holds Metal Coat. | Onix | Steelix | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::onix_needs_a_level_with_evolution_during_battle --> <!-- observed STEELIX, expected ONIX --> |
| After battle. Onix. It holds Metal Coat. | Onix | Steelix | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::onix_needs_a_level_with_evolution_after_battle --> <!-- observed STEELIX, expected ONIX --> |
| During battle. Scyther. It holds Hard Stone. | Scyther | Kleavor | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::scyther_needs_a_level_with_evolution_during_battle --> <!-- observed KLEAVOR, expected SCYTHER --> |
| After battle. Scyther. It holds Hard Stone. | Scyther | Kleavor | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::scyther_needs_a_level_with_evolution_after_battle --> <!-- observed KLEAVOR, expected SCYTHER --> |
| During battle. Check the item on Onix. | Metal Coat | No item | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::onix_keeps_the_metal_coat_without_a_level_with_evolution_during_battle --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| After battle. Check the item on Onix. | Metal Coat | No item | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::onix_keeps_the_metal_coat_without_a_level_with_evolution_after_battle --> <!-- observed NO_ITEM, expected METAL_COAT --> |
| During battle. Check the item on Scyther. | Hard Stone | No item | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::scyther_keeps_the_hard_stone_without_a_level_with_evolution_during_battle --> <!-- observed NO_ITEM, expected HARD_STONE --> |
| After battle. Check the item on Scyther. | Hard Stone | No item | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::scyther_keeps_the_hard_stone_without_a_level_with_evolution_after_battle --> <!-- observed NO_ITEM, expected HARD_STONE --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The third knockout gives no level and no critical hit. | All eight species stay the same. Both holders keep their items. |
| The third critical hit also gives a level. | All eight species evolve. The game consumes Metal Coat and Hard Stone. |
| Galarian Farfetch'd has three critical hits and HP at victory. | It evolves without a level. A Revive can restore the required HP. |

**Earlier game.** I repeated all 20 checks in this table on [8d20fd09][game-8d20fd09].
Each check gave the same result as on the reference game.

## A level on the third critical hit

**Cause.** The [third hit](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2973-L2979) sets a second evolution request. The [battle routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/evolve_battle.asm#L31-L36) and its [cancellation path](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/evolve_battle.asm#L88-L98) leave that request for the end of battle.

**Possible correction.** Limit the request to the correct species and form. Clear the request for that slot when the battle routine starts the evolution. A cancellation must not start another attempt.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], the battle routine cleared the slot in `wEvolvableFlags` after `CheckHowToEvolve` found a method and before the evolution started. It also checked the species and form on the third hit. All four checks and all 34 cancellation tests passed. The 24 [item failures](#held-items-after-evolution) stayed the same.

The [tests](../tests/battles/evolution/critical_trigger.rs) select evolution during battle.
The third critical hit gives one level. The last hit gives no level and is not critical.
The tests check the species before the last hit and after victory.
Each cancellation test also checks the message that confirms the stop.

[Bulbasaur](https://wiki.pokemonwiki.com/wiki/フシギダネ) must become Ivysaur first.
[Ivysaur](https://wiki.pokemonwiki.com/wiki/フシギソウ) needs a new level to evolve again.
For the Polished Crystal option, the tests expect one offer for the same event.

**Earlier game.** All four checks in this table gave the same results on [8d20fd09][game-8d20fd09].

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Bulbasaur reaches level 32. Accept the first evolution. | Ivysaur | Venusaur | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::a_level_on_the_third_critical_hit_cannot_give_two_evolutions --> <!-- observed VENUSAUR, expected IVYSAUR --> |
| Press B for Galarian Farfetch'd. | Galarian Farfetch'd | Sirfetch'd | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::the_last_turn_without_a_new_critical_hit_respects_the_b_button --> <!-- observed SIRFETCH_D, expected FARFETCH_D --> |
| Press B for Onix. Check the species. | Onix | Steelix | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::a_third_critical_hit_cannot_cancel_the_choice_to_keep_onix --> <!-- observed STEELIX, expected ONIX --> |
| Press B for Onix. Check the item. | Metal Coat | No item | [1df8af2c][game-1df8af2c] <!-- test evolution::critical_trigger::cancellation_on_the_third_critical_hit_preserves_the_metal_coat --> <!-- observed NO_ITEM, expected METAL_COAT --> |

| Control that passed | Expected and actual result |
| --- | --- |
| An ordinary hit gives the same level. | Bulbasaur evolves once. If the player presses B for Onix, it keeps Metal Coat. |
| Select evolution after battle. Give Bulbasaur the same level. | Ivysaur is in the party after victory with either kind of hit. |
| Accept the evolution of Galarian Farfetch'd. | Sirfetch'd stays in the party. |

## Leech Seed

**Cause.** The [seed routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L532-L554) saves one eighth of maximum HP before the hit. It [halves this amount](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5210-L5213) even if the target lost less HP. The Liquid Ooze branch also omits the Magic Guard check.

**Possible correction.** Check Magic Guard before damage from Liquid Ooze. Confirm the intended recovery fraction separately. For the standard rule, use the HP actually lost.

**Local check.** On a copy of [8d20fd09][game-8d20fd09], the game used the HP that the target lost. It did not divide the amount by two. Magic Guard also stopped Liquid Ooze. All 57 Leech Seed tests on that build passed. This check uses the standard rule for the amount. See the game change below.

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
| Recovery for Venusaur at 30 HP | Gain 29 HP. End with 59 HP. | Gain 14 HP. End with 44 HP. | [1df8af2c][game-1df8af2c] <!-- test moves::leech_seed::seed_heals_by_the_amount_lost --> <!-- observed 14, expected 29 --> |
| Recovery for Eevee at 20 HP after a switch | Gain 29 HP. End with 49 HP. | Gain 14 HP. End with 34 HP. | [1df8af2c][game-1df8af2c] <!-- test moves::leech_seed::seed_heals_the_replacement_by_the_full_amount --> <!-- observed 34, expected 49 --> |
| Player. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_a_healthy_target_supplies_fourteen_hp --> <!-- observed 47, expected 54 --> |
| Player. Big Root. Tentacool loses 14 HP. | Abra ends with 58 HP. | Abra ends with 49 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_big_root_increases_recovery_to_eighteen --> <!-- observed 49, expected 58 --> |
| Player. Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 26 HP. | Abra ends with 33 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_liquid_ooze_removes_fourteen_hp --> <!-- observed 33, expected 26 --> |
| Player. Big Root and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 22 HP. | Abra ends with 31 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_big_root_increases_ooze_damage_to_eighteen --> <!-- observed 31, expected 22 --> |
| Player. Magic Guard and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 40 HP. | Abra ends with 33 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_magic_guard_stops_liquid_ooze --> <!-- observed 33, expected 40 --> |
| Player. Magic Guard. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_magic_guard_allows_seed_recovery --> <!-- observed 47, expected 54 --> |
| Player. Tentacool has 8 HP. | Abra ends with 48 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_recovery_uses_the_last_eight_hp --> <!-- observed 47, expected 48 --> |
| Player. Tentacool has 1 HP. | Abra ends with 41 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_recovery_uses_the_last_hp --> <!-- observed 47, expected 41 --> |
| Player. Liquid Ooze. Tentacool has 1 HP. | Abra ends with 39 HP. | Abra ends with 33 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_ooze_uses_the_last_hp --> <!-- observed 33, expected 39 --> |
| Player. Big Root. Tentacool has 8 HP. | Abra ends with 50 HP. | Abra ends with 49 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_big_root_applies_to_the_last_eight_hp --> <!-- observed 49, expected 50 --> |
| Player. Liquid Ooze. Abra starts at 100 HP. | Abra ends with 86 HP. | Abra ends with 93 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_liquid_ooze_hurts_at_full_hp --> <!-- observed 93, expected 86 --> |
| Player. Eevee enters with Big Root. | Eevee ends with 48 HP. | Eevee ends with 39 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_the_replacement_uses_its_own_big_root --> <!-- observed 39, expected 48 --> |
| Player. Eevee enters without the previous member’s Big Root. | Eevee ends with 44 HP. | Eevee ends with 37 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::player_the_replacement_cannot_use_the_previous_big_root --> <!-- observed 37, expected 44 --> |
| Opponent. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_a_healthy_target_supplies_fourteen_hp --> <!-- observed 47, expected 54 --> |
| Opponent. Big Root. Tentacool loses 14 HP. | Abra ends with 58 HP. | Abra ends with 49 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_big_root_increases_recovery_to_eighteen --> <!-- observed 49, expected 58 --> |
| Opponent. Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 26 HP. | Abra ends with 33 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_liquid_ooze_removes_fourteen_hp --> <!-- observed 33, expected 26 --> |
| Opponent. Big Root and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 22 HP. | Abra ends with 31 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_big_root_increases_ooze_damage_to_eighteen --> <!-- observed 31, expected 22 --> |
| Opponent. Magic Guard and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 40 HP. | Abra ends with 33 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_magic_guard_stops_liquid_ooze --> <!-- observed 33, expected 40 --> |
| Opponent. Magic Guard. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_magic_guard_allows_seed_recovery --> <!-- observed 47, expected 54 --> |
| Opponent. Tentacool has 8 HP. | Abra ends with 48 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_recovery_uses_the_last_eight_hp --> <!-- observed 47, expected 48 --> |
| Opponent. Tentacool has 1 HP. | Abra ends with 41 HP. | Abra ends with 47 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_recovery_uses_the_last_hp --> <!-- observed 47, expected 41 --> |
| Opponent. Liquid Ooze. Tentacool has 1 HP. | Abra ends with 39 HP. | Abra ends with 33 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_ooze_uses_the_last_hp --> <!-- observed 33, expected 39 --> |
| Opponent. Big Root. Tentacool has 8 HP. | Abra ends with 50 HP. | Abra ends with 49 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_big_root_applies_to_the_last_eight_hp --> <!-- observed 49, expected 50 --> |
| Opponent. Liquid Ooze. Abra starts at 100 HP. | Abra ends with 86 HP. | Abra ends with 93 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_liquid_ooze_hurts_at_full_hp --> <!-- observed 93, expected 86 --> |
| Opponent. Eevee enters with Big Root. | Eevee ends with 48 HP. | Eevee ends with 39 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_the_replacement_uses_its_own_big_root --> <!-- observed 39, expected 48 --> |
| Opponent. Eevee enters without the previous member’s Big Root. | Eevee ends with 44 HP. | Eevee ends with 37 HP. | [1df8af2c][game-1df8af2c] <!-- test health::leech_seed::opponent_the_replacement_cannot_use_the_previous_big_root --> <!-- observed 37, expected 44 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| HP loss from a hit on Snorlax at 235 HP | Snorlax loses 29 HP. |
| HP loss and recovery after a miss | Snorlax loses 0 HP. The recipient gains 0 HP. |
| Abra starts at 98 HP. Tentacool loses 14 HP. | Abra stops at 100 HP. |
| Abra starts at 1 HP. Tentacool has Liquid Ooze. | Abra faints. |
| The target has Magic Guard. | The seed stays on the target. Both members keep their HP. |
| The target uses Protect, uses Substitute, or has the Grass type. | The move fails. The seed removes no HP. |

## Held items after evolution

**Cause.** The [evolution routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L296-L302) clears the item in the temporary record. The [battle update](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/evolve_battle.asm#L38-L53) skips the item. The [backup routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L292-L315) can restore the original item after victory.

**Possible correction.** After successful evolution, clear the matching item in that party slot's backup. Clear the active item only if the same member used it. Preserve other items after Trick or a bench evolution.

**Local check.** On a copy of [1df8af2c][game-1df8af2c], I replaced only `engine/pokemon/evolve.asm` with the file from [PR 1785](https://github.com/Rangi42/polishedcrystal/pull/1785) at [84b7076c](https://github.com/Rangi42/polishedcrystal/commit/84b7076c6ef7898f326efc40a53e0888aa170e38). All 24 item checks and all 502 ordinary evolution tests passed. The other 34 evolution failures stayed the same.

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
| Kingdra, active record immediately after evolution during battle | No item | Dragon Scale | [1df8af2c][game-1df8af2c] <!-- test evolution::during_battle_consumes_the_dragon_scale --> <!-- observed DRAGON_SCALE, expected NO_ITEM --> |
| Kingdra, party record after victory with evolution during battle | No item | Dragon Scale | [1df8af2c][game-1df8af2c] <!-- test evolution::during_battle_does_not_restore_the_dragon_scale_on_exit --> <!-- observed DRAGON_SCALE, expected NO_ITEM --> |
| Steelix, active record immediately after evolution during battle | No item | Metal Coat | [1df8af2c][game-1df8af2c] <!-- test evolution::consumption::active_steelix_loses_the_metal_coat_during_battle --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Steelix, backup immediately after evolution during battle | No item (0) | Metal Coat (129) | [1df8af2c][game-1df8af2c] <!-- test evolution::consumption::evolution_clears_the_matching_item_backup --> <!-- observed 129, expected 0 --> |
| Steelix, active record for evolution after battle | No item (0) | Metal Coat (129) | [1df8af2c][game-1df8af2c] <!-- test evolution::consumption::after_battle_clears_the_active_item_record --> <!-- observed 129, expected 0 --> |
| Steelix, backup for evolution after battle | No item (0) | Metal Coat (129) | [1df8af2c][game-1df8af2c] <!-- test evolution::consumption::after_battle_clears_the_matching_item_backup --> <!-- observed 129, expected 0 --> |
| Steelix, original party slot after evolution on the bench and victory | No item | Metal Coat | [1df8af2c][game-1df8af2c] <!-- test evolution::consumption::bench_evolution_consumes_only_the_item_in_the_original_slot --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Steelix, active record after Trick supplies the Metal Coat | No item | Metal Coat | [1df8af2c][game-1df8af2c] <!-- test evolution::consumption::evolution_consumes_the_active_item_from_trick --> <!-- observed METAL_COAT, expected NO_ITEM --> |

### Sixteen failures in the party after victory

In the [held item tests](../tests/battles/evolution/held.rs), each member evolves during battle.
Each check reads the party slot after victory.

| Failed check | Expected item after victory | Actual item after victory | Game commit |
| --- | --- | --- | --- |
| Poliwhirl to Politoed | No item | King's Rock | [1df8af2c][game-1df8af2c] <!-- test evolution::held::poliwhirl::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Slowpoke to Slowking | No item | King's Rock | [1df8af2c][game-1df8af2c] <!-- test evolution::held::slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Galarian Slowpoke to Galarian Slowking | No item | King's Rock | [1df8af2c][game-1df8af2c] <!-- test evolution::held::galarian_slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Onix to Steelix | No item | Metal Coat | [1df8af2c][game-1df8af2c] <!-- test evolution::held::onix::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Koffing to Galarian Weezing | No item | Charcoal | [1df8af2c][game-1df8af2c] <!-- test evolution::held::koffing::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed CHARCOAL, expected NO_ITEM --> |
| Rhydon to Rhyperior | No item | Protector | [1df8af2c][game-1df8af2c] <!-- test evolution::held::rhydon::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed PROTECTOR, expected NO_ITEM --> |
| Scyther to Scizor | No item | Metal Coat | [1df8af2c][game-1df8af2c] <!-- test evolution::held::scyther_metal_coat::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Scyther to Kleavor | No item | Hard Stone | [1df8af2c][game-1df8af2c] <!-- test evolution::held::scyther_hard_stone::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed HARD_STONE, expected NO_ITEM --> |
| Electabuzz to Electivire | No item | Electirizer | [1df8af2c][game-1df8af2c] <!-- test evolution::held::electabuzz::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed ELECTIRIZER, expected NO_ITEM --> |
| Magmar to Magmortar | No item | Magmarizer | [1df8af2c][game-1df8af2c] <!-- test evolution::held::magmar::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed MAGMARIZER, expected NO_ITEM --> |
| Porygon to Porygon2 | No item | Up-Grade | [1df8af2c][game-1df8af2c] <!-- test evolution::held::porygon::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed UPGRADE, expected NO_ITEM --> |
| Porygon2 to Porygon-Z | No item | Dubious Disc | [1df8af2c][game-1df8af2c] <!-- test evolution::held::porygon2::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed DUBIOUS_DISC, expected NO_ITEM --> |
| Gligar to Gliscor | No item | Razor Fang | [1df8af2c][game-1df8af2c] <!-- test evolution::held::gligar::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_FANG, expected NO_ITEM --> |
| Sneasel to Weavile | No item | Razor Claw | [1df8af2c][game-1df8af2c] <!-- test evolution::held::sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_CLAW, expected NO_ITEM --> |
| Hisuian Sneasel to Sneasler | No item | Razor Claw | [1df8af2c][game-1df8af2c] <!-- test evolution::held::hisuian_sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_CLAW, expected NO_ITEM --> |
| Happiny to Chansey | No item | Oval Stone | [1df8af2c][game-1df8af2c] <!-- test evolution::held::happiny::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed OVAL_STONE, expected NO_ITEM --> |

### Controls that passed on the reference game

| Control that passed | Expected and actual result |
| --- | --- |
| Kingdra, party record immediately after evolution during battle | No item |
| Kingdra, party record when evolution occurs after battle | No item |
| The 16 members above, party record when evolution occurs after battle | No item |
| Eevee stays active while Onix evolves on the bench. | Eevee keeps its own Metal Coat. |
| Bulbasaur evolves with Leftovers. | Ivysaur keeps Leftovers. |

Refer to the [procedure for the PR build](mechanics.md#check-the-proposed-correction).

## Check a difference

To check all tests on a new revision, use [one complete run](../CONTRIBUTING.md#check-all-battles-in-one-run).
The `--full` check compares the saved results with the report.

1. Start the control tests with `cargo battle`.
2. Use `cargo regressions` to start all the separate tests.
3. To select one group, use a filter. For example, use `cargo regressions abilities::magic_bounce::`.
4. To include the controls, use `cargo battle abilities::magic_bounce:: -- --include-ignored`.
5. Open the [failure files](../README.md#examine-a-failure).
6. Compare the test output with the applicable table.
7. For a new game commit, repeat each check and its controls.
8. If a check fails again, record the new result and the new game commit in that row.
9. Change a commit link only after a new test of that revision.
10. Verify the cause for each group. Give a link to the game source at the tested commit.
11. If the reference game passes the check, remove the failure row and the applicable `ignore` setting.
12. For a [test on both sides](tests.md#a-test-for-each-side), keep the setting for the side that still fails.
13. Remove empty groups and update the counts.

A failure gives `cargo regressions` a nonzero exit code.
The [GitHub job](../.github/workflows/test.yml) reports these results in its summary.
Each row contains the test name and the observed values in HTML comments.
The job verifies the name and the result for every row.
It checks the total and the number of failures in each group.
It also checks that the cause links to the game source at the tested commit.
Use `cargo coverage --regressions .local/regressions.log` to repeat the comparison with the saved log.
Check the setup of each new pass before you remove its row.
A new failure, a new pass, or a change in the failure message or values stops the job.
A build error, an incomplete run, or a failure in the usual group also stops the job.

[game-cc0884a9]: https://github.com/Rangi42/polishedcrystal/commit/cc0884a9ead5f7fc5a8ebb0f822b78097698342a
[game-1df8af2c]: https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0
[game-b9f0bc5b]: https://github.com/Rangi42/polishedcrystal/commit/b9f0bc5b9887bc0ff56714a2def9d98f096650fa
[game-b5bea1b3]: https://github.com/Rangi42/polishedcrystal/commit/b5bea1b316f85d691df4b4f3b7eb33cf688df852
[game-3298be93]: https://github.com/Rangi42/polishedcrystal/commit/3298be930b406428a08ad7c97dc2e7736757c51e
[game-18e2f134]: https://github.com/Rangi42/polishedcrystal/commit/18e2f134134f5fa2702c53451e94231fd1ee0b64
[game-8d20fd09]: https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194
