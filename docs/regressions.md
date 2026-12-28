# Separate regression tests

**453 checks failed on [reference game 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194).**
Each row in a failure table shows one failed check.
The **Expected** column gives the rule that the test checks.
The **Actual** column gives the result from the reference game.
The **Game commit** column links to the exact game source for that observation.
The control tables show only tests that passed.
Results from other builds have a separate label.

| Test group | Failed checks | Difference on the reference game |
| --- | ---: | --- |
| [Innards Out](#innards-out) | 7 | The game stops before it can remove HP from the attacker. |
| [Magic Bounce](#magic-bounce) | 3 | The game uses all PP, shows the wrong move, and does not apply Growl to the attacker. |
| [Weak Armor](#weak-armor) | 6 | Neither stat changes after a physical hit. |
| [Cud Chew](#cud-chew) | 2 | The second use of an Oran Berry restores too many HP. |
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
| [Heavy Boots and Toxic Spikes](#heavy-boots-and-toxic-spikes) | 3 | A grounded Poison type with Heavy Boots leaves all layers on the field. |
| [Synchronize and Toxic Spikes](#synchronize-and-toxic-spikes) | 3 | The game also gives poison to the opponent when Abra enters Toxic Spikes. |
| [Sheer Force and Rapid Spin](#sheer-force-and-rapid-spin) | 4 | Rapid Spin removes four effects when the user has Sheer Force. |
| [Magic Guard and bad poison](#magic-guard-and-bad-poison) | 3 | Magic Guard stops the bad poison counter. The next damage is too low. |
| [Magic Guard and Black Sludge](#magic-guard-and-black-sludge) | 3 | Black Sludge damages both holders through Magic Guard. |
| [Magic Guard and trap duration](#magic-guard-and-trap-duration) | 5 | Wrap, Fire Spin, and Whirlpool do not count down against Magic Guard. |
| [Damage on the last turn of a trap](#damage-on-the-last-turn-of-a-trap) | 9 | Each trap causes damage once less than the duration. Confirm the intended rule. |
| [Prankster and Soundproof](#prankster-and-soundproof) | 4 | Screech and Perish Song affect Electrode through Soundproof when Murkrow has Prankster. |
| [Custap Berry before a move](#custap-berry-before-a-move) | 6 | Eevee keeps its Custap Berry when the two actions have different priorities. |
| [Held items during two switches](#held-items-during-two-switches) | 5 | Custap Berry and Lagging Tail reverse the switch order. The game uses the berry. |
| [Lower evasion and accuracy abilities](#lower-evasion-and-accuracy-abilities) | 3 | Keen Eye, Illuminate, and Mind’s Eye use the decrease in evasion. |
| [Sunlight and move accuracy](#sunlight-and-move-accuracy) | 8 | In sunlight, Thunder and Hurricane use a base accuracy of 70 instead of 50. |
| [Sturdy and Focus items](#sturdy-and-focus-items) | 4 | Onix consumes a Focus Sash or faints when a Focus Band fails. |
| [Roar and Protect](#roar-and-protect) | 2 | Protect stops Roar. The game rule needs confirmation. |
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
| [Binding moves against a substitute](#binding-moves-against-a-substitute) | 6 | The move does no damage to the substitute. |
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
| [Leech Seed](#leech-seed) | 28 | The amount of recovery or damage can exceed or fall below the actual HP loss. |
| [Held items after evolution](#held-items-after-evolution) | 24 | The active record or the backup keeps the item. Some items return after victory. |

## Innards Out

[Quick Attack](../tests/battles/abilities/innards_out.rs) causes Victreebel to faint at 10 HP.
[Innards Out](https://pokemondb.net/ability/innards-out) must remove the same number of HP from Snorlax.
The [additional tests](../tests/battles/health/innards_out.rs) use Dragon Rage.
With Parental Bond, [Innards Out](https://bulbapedia.bulbagarden.net/wiki/Innards_Out_(Ability)#Effect) counts the [total damage](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L2127-L2134) of both hits.
[Magic Guard](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L2452-L2459) must prevent indirect damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| HP loss for Snorlax | Snorlax loses 10 HP. The battle ends. | The game stops with error 001 (`rst 38h`) before HP loss. | [8d20fd09][game-8d20fd09] <!-- test abilities::innards_out::attacker_loses_the_targets_remaining_hp --> <!-- observed game crash, code 1 --> |
| Player. Dragon Rage removes the last 17 HP. | Kangaskhan loses 17 HP. | The game stops with error 001 before the battle ends. | [8d20fd09][game-8d20fd09] <!-- test health::innards_out::player_a_noncontact_hit_costs_the_last_seventeen_hp --> <!-- observed game crash, code 1 --> |
| Player. Parental Bond removes 40 HP and then 13 HP. | Kangaskhan loses 53 HP. | The game stops with error 001 before the battle ends. | [8d20fd09][game-8d20fd09] <!-- test health::innards_out::player_a_second_hit_costs_the_total_loss --> <!-- observed game crash, code 1 --> |
| Player. Clefairy with Magic Guard removes the last 17 HP. | Clefairy loses 0 HP. The battle ends. | The game stops with error 001 before the battle ends. | [8d20fd09][game-8d20fd09] <!-- test health::innards_out::player_magic_guard_prevents_damage_from_the_knockout --> <!-- observed game crash, code 1 --> |
| Opponent. Dragon Rage removes the last 17 HP. | Kangaskhan loses 17 HP. | The game stops with error 001 before the battle ends. | [8d20fd09][game-8d20fd09] <!-- test health::innards_out::opponent_a_noncontact_hit_costs_the_last_seventeen_hp --> <!-- observed game crash, code 1 --> |
| Opponent. Parental Bond removes 40 HP and then 13 HP. | Kangaskhan loses 53 HP. | The game stops with error 001 before the battle ends. | [8d20fd09][game-8d20fd09] <!-- test health::innards_out::opponent_a_second_hit_costs_the_total_loss --> <!-- observed game crash, code 1 --> |
| Opponent. Clefairy with Magic Guard removes the last 17 HP. | Clefairy loses 0 HP. The battle ends. | The game stops with error 001 before the battle ends. | [8d20fd09][game-8d20fd09] <!-- test health::innards_out::opponent_magic_guard_prevents_damage_from_the_knockout --> <!-- observed game crash, code 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Victreebel has Chlorophyll. | Snorlax loses 0 HP. The battle ends. |
| Victreebel has Innards Out and survives. | Snorlax loses 0 HP. The next turn starts. |
| Kangaskhan hits once. Victreebel starts with 53 HP. | Victreebel keeps 13 HP. Kangaskhan loses 0 HP. |
| Kangaskhan hits twice. Victreebel starts with 81 HP. | Victreebel keeps 1 HP. Kangaskhan loses 0 HP. |
| Koffing with Neutralizing Gas removes the last 17 HP. | Koffing loses 0 HP. The battle ends. |
| Victreebel faints from a burn. | The other member loses 0 HP. The battle ends. |

**Cause.** The [call in InnardsOutAbility](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L609-L611) uses address `4ae6` in bank `20`.
This address contains `BattleText_UserAteItem`.
The routine `GetFutureSightUser` is in bank `0d` at the same address.

**Other build.** A temporary build from [8d20fd09][game-8d20fd09] used `farcall GetFutureSightUser` in this routine.
This was the only source change.
The three initial tests for the ability passed. Snorlax lost 10 HP in the knockout test.

**Dragon Rage on the comparison builds.** The build with only the call change passed 20 of 22 additional tests.
Kangaskhan lost 17 HP after one hit and 53 HP after two hits.
On each side, Clefairy lost 17 HP with Magic Guard. The expected loss was 0 HP.
A second build also checked Magic Guard before damage.
All 22 additional tests passed on that build.

## Magic Bounce

In the [tests for issue 1763](../tests/battles/abilities/magic_bounce.rs), Espeon uses Splash first.
Eevee then uses Growl with 3 PP.
[Magic Bounce](https://www.polisheddex.app/abilities/magicbounce) must reflect Growl once.
Refer to [issue 1763](https://github.com/Rangi42/polishedcrystal/issues/1763).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| PP for Growl after the turn | 2 PP remain. | 0 PP remain. | [8d20fd09][game-8d20fd09] <!-- test abilities::magic_bounce::reflected_move_costs_one_pp --> <!-- observed 0, expected 2 --> |
| Attack change for Eevee | −1 stage | 0 stages | [8d20fd09][game-8d20fd09] <!-- test abilities::magic_bounce::reflects_growl --> <!-- observed 0, expected -1 --> |
| Message `Foe Eevee used Splash!` | 0 occurrences | 3 occurrences | [8d20fd09][game-8d20fd09] <!-- test abilities::magic_bounce::reflection_does_not_announce_the_targets_move_for_the_foe --> <!-- observed unexpected text "Foe Eevee used Splash!" in [ --> |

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
| Defense change after Tackle | −1 stage | 0 stages | [8d20fd09][game-8d20fd09] <!-- test abilities::weak_armor::physical_damage_lowers_defense --> <!-- observed 0, expected -1 --> |
| Speed change after Tackle | +2 stages | 0 stages | [8d20fd09][game-8d20fd09] <!-- test abilities::weak_armor::physical_damage_raises_speed_by_two --> <!-- observed 0, expected 2 --> |
| Defense of the player after two hits | −2 stages | 0 stages | [8d20fd09][game-8d20fd09] <!-- test hits::reaction::player_weak_armor_changes_defense_on_both_hits --> <!-- observed 0, expected -2 --> |
| Speed of the player after two hits | +4 stages | 0 stages | [8d20fd09][game-8d20fd09] <!-- test hits::reaction::player_weak_armor_changes_speed_on_both_hits --> <!-- observed 0, expected 4 --> |
| Defense of the opponent after two hits | −2 stages | 0 stages | [8d20fd09][game-8d20fd09] <!-- test hits::reaction::opponent_weak_armor_changes_defense_on_both_hits --> <!-- observed 0, expected -2 --> |
| Speed of the opponent after two hits | +4 stages | 0 stages | [8d20fd09][game-8d20fd09] <!-- test hits::reaction::opponent_weak_armor_changes_speed_on_both_hits --> <!-- observed 0, expected 4 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Water Gun hits Kabuto with Weak Armor. | Defense and Speed stay at 0 stages. |
| Tackle hits Kabuto with Swift Swim. | Defense and Speed stay at 0 stages. |
| Bonemerang hits Kabuto with Swift Swim on each side. | Defense and Speed stay at 0 stages. |

**Diagnostic data.** The same two checks failed with the game menu on each side.
At the start of `WeakArmorAbility`, register B had the ability number 112.
The category of Tackle was 0.

[BattleJumptable](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/home/battle.asm#L342-L362) writes the ability number to register B before the call.
[WeakArmorAbility](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L1143-L1147) reads B as the move category.
In a separate build, the routine restored the saved registers before the call.
All six Weak Armor checks and their controls passed on that build.

## Cud Chew

[Cud Chew](https://pokemondb.net/ability/cud-chew) must repeat the berry effect at the end of the next turn.
In the [tests](../tests/battles/abilities/cud_chew.rs), Dragon Rage causes the first use of the berry.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Second Oran Berry at 80 HP | Gain 10 HP. End with 90 HP. | Gain 80 HP. End with 160 HP. | [8d20fd09][game-8d20fd09] <!-- test abilities::cud_chew::restores_ten_more_hp_on_the_next_turn --> <!-- observed 160, expected 90 --> |
| Second Oran Berry at 50 HP | Gain 10 HP. End with 60 HP. | Gain 50 HP. End with 100 HP. | [8d20fd09][game-8d20fd09] <!-- test abilities::cud_chew::the_second_oran_heal_is_independent_of_hp --> <!-- observed 100, expected 60 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| First Oran Berry at 70 HP | HP increases to 80. |
| Time of the Cud Chew message | The message occurs on turn 2 only. |
| Second Sitrus Berry at 88 HP | HP increases to 136. |
| Either berry without Cud Chew | The second recovery does not occur. |

## Pain Split

The [tests](../tests/battles/moves/pain_split.rs) use the [standard rule for Pain Split](https://bulbapedia.bulbagarden.net/wiki/Pain_Split_(move)).
Protect and a substitute must prevent the HP transfer.
Each pair of values gives the player HP first and the opponent HP second.
The [Crobat tests](../tests/battles/health/pain_split.rs) use 140 HP for Crobat and 83 HP for Mew.
Substitute decreases the HP of Mew to 40 before Pain Split.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Squirtle uses Protect against Gastly. | 40 HP and 100 HP | 70 HP and 70 HP | [8d20fd09][game-8d20fd09] <!-- test moves::pain_split::protect_prevents_the_hp_transfer --> <!-- observed (70, 70), expected (40, 100) --> |
| Gastly uses Pain Split against the player with Protect. | 100 HP and 40 HP | 70 HP and 70 HP | [8d20fd09][game-8d20fd09] <!-- test moves::pain_split::protect_prevents_the_transfer_to_the_opponent --> <!-- observed (70, 70), expected (100, 40) --> |
| Squirtle has a substitute before Pain Split. | 40 HP and 90 HP | 65 HP and 65 HP | [8d20fd09][game-8d20fd09] <!-- test moves::pain_split::a_substitute_prevents_the_hp_transfer --> <!-- observed (65, 65), expected (40, 90) --> |
| Player. Crobat has Inner Focus. Mew uses a substitute. | Crobat has 140 HP. Mew has 40 HP. | Each Pokémon has 90 HP. | [8d20fd09][game-8d20fd09] <!-- test health::pain_split::player_inner_focus_cannot_bypass_a_substitute --> <!-- observed (90, 90), expected (140, 40) --> |
| Player. Crobat has Infiltrator. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [8d20fd09][game-8d20fd09] <!-- test health::pain_split::player_infiltrator_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Player. Crobat has Inner Focus. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [8d20fd09][game-8d20fd09] <!-- test health::pain_split::player_inner_focus_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Opponent. Crobat has Inner Focus. Mew uses a substitute. | Crobat has 140 HP. Mew has 40 HP. | Each Pokémon has 90 HP. | [8d20fd09][game-8d20fd09] <!-- test health::pain_split::opponent_inner_focus_cannot_bypass_a_substitute --> <!-- observed (90, 90), expected (140, 40) --> |
| Opponent. Crobat has Infiltrator. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [8d20fd09][game-8d20fd09] <!-- test health::pain_split::opponent_infiltrator_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |
| Opponent. Crobat has Inner Focus. Mew uses Protect. | Crobat has 140 HP. Mew has 83 HP. | Each Pokémon has 111 HP. | [8d20fd09][game-8d20fd09] <!-- test health::pain_split::opponent_inner_focus_cannot_bypass_protect --> <!-- observed (111, 111), expected (140, 83) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Neither side uses Protect. | 40 HP and 100 HP become 70 HP and 70 HP on either side. |
| Gastly is underground. | 40 HP and 100 HP stay the same. |
| Squirtle uses Protect against Tackle. | Squirtle loses 0 HP. |
| Crobat has Infiltrator. Mew has a substitute. | Each Pokémon has 90 HP. |
| Crobat has Inner Focus. Mew uses Splash. | Each Pokémon has 111 HP. |

**Diagnostic data.** The game shows `Foe Squirtle protected itself!` before `The battlers shared pain!`.
The [move routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/pain_split.asm#L1-L6) checks for a hidden target.
The [hidden target check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L6483-L6487) covers Fly and Dig.

A comparison build checked the move failure flag and the substitute before the HP transfer.
All 66 HP tests for Pain Split and the eight initial tests for the move passed in that build.

## Brave Bird

**The rule for Polished Crystal needs confirmation.**
The [standard rule](https://pokemondb.net/move/brave-bird) specifies recoil of one third of the damage.
The [game features](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#battle-mechanics) specify this amount for Double-Edge and Flare Blitz.
They do not specify the amount for Brave Bird.

| Failed check | Expected under the standard rule | Actual | Game commit |
| --- | --- | --- | --- |
| [Brave Bird](../tests/battles/moves/brave_bird.rs) removes 118 HP from Snorlax. | Aerodactyl loses 39 HP. | Aerodactyl loses 29 HP. | [8d20fd09][game-8d20fd09] <!-- test moves::brave_bird::recoil_costs_one_third_of_damage --> <!-- observed 29, expected 39 --> |
| Player. Aerodactyl has Unnerve. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [8d20fd09][game-8d20fd09] <!-- test health::recoil::player_brave_bird_cost_depends_on_the_last_twelve_hp --> <!-- observed 3, expected 4 --> |
| Player. Clefairy has Cute Charm. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [8d20fd09][game-8d20fd09] <!-- test health::recoil::player_brave_bird_cute_charm_permits_recoil --> <!-- observed 3, expected 4 --> |
| Opponent. Aerodactyl has Unnerve. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [8d20fd09][game-8d20fd09] <!-- test health::recoil::opponent_brave_bird_cost_depends_on_the_last_twelve_hp --> <!-- observed 3, expected 4 --> |
| Opponent. Clefairy has Cute Charm. Mew loses 12 HP. | The user loses 4 HP. | The user loses 3 HP. | [8d20fd09][game-8d20fd09] <!-- test health::recoil::opponent_brave_bird_cute_charm_permits_recoil --> <!-- observed 3, expected 4 --> |
| Player. The substitute loses 28 HP. | Mew loses 9 HP. | Mew loses 7 HP. | [8d20fd09][game-8d20fd09] <!-- test health::substitute::player_brave_bird_recoil_on_a_break --> <!-- observed 7, expected 9 --> |
| Player. The substitute loses 15 HP. | Mew loses 5 HP. | Mew loses 3 HP. | [8d20fd09][game-8d20fd09] <!-- test health::substitute::player_brave_bird_recoil_on_a_partial_hit --> <!-- observed 3, expected 5 --> |
| Opponent. The substitute loses 28 HP. | Mew loses 9 HP. | Mew loses 7 HP. | [8d20fd09][game-8d20fd09] <!-- test health::substitute::opponent_brave_bird_recoil_on_a_break --> <!-- observed 7, expected 9 --> |
| Opponent. The substitute loses 15 HP. | Mew loses 5 HP. | Mew loses 3 HP. | [8d20fd09][game-8d20fd09] <!-- test health::substitute::opponent_brave_bird_recoil_on_a_partial_hit --> <!-- observed 3, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Aerodactyl has Rock Head. | Aerodactyl loses 0 HP. |
| Aerodactyl uses Double-Edge without Rock Head. | Recoil is one third of the damage. |
| Mew has 1 HP. Brave Bird knocks out Mew. | Aerodactyl loses 1 HP. |
| The user has Magic Guard or Rock Head. Mew loses 12 HP. | The user keeps all its HP. |
| Mew has 12 HP. Double-Edge or Flare Blitz knocks out Mew. | The user loses 4 HP. |
| A substitute has 28 HP. Double-Edge breaks it. | Mew loses 9 HP. Tentacool keeps its HP. |

The [tests with Mew](../tests/battles/health/recoil.rs) use the actual HP loss on the last hit.
The [recoil routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5934-L5955) applies the same fraction to Brave Bird and Take Down.
A comparison build used the fraction for Double-Edge with Brave Bird.
All 90 recoil tests passed in that build.

The [substitute tests](../tests/battles/health/substitute.rs) check the HP of Tentacool and its substitute separately.
The same comparison build passed all 76 substitute tests and all three original Brave Bird tests.

## Skill Swap

In the [tests](../tests/battles/moves/skill_swap.rs), Eevee has Run Away and Koffing has Levitate.
[Skill Swap](https://bulbapedia.bulbagarden.net/wiki/Skill_Swap_(move)) must respect Protect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Ability of Eevee after Koffing uses Protect | Run Away | Levitate | [8d20fd09][game-8d20fd09] <!-- test moves::skill_swap::protect_keeps_the_users_original_ability --> <!-- observed LEVITATE, expected RUN_AWAY --> |
| Ability of Koffing after it uses Protect | Levitate | Run Away | [8d20fd09][game-8d20fd09] <!-- test moves::skill_swap::protect_keeps_the_opponents_original_ability --> <!-- observed RUN_AWAY, expected LEVITATE --> |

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
| Two moves | Swords Dance. Attack +2. | Empty slot 4. Attack 0. | [8d20fd09][game-8d20fd09] <!-- test moves::sleep_talk::uses_the_other_move_during_sleep --> <!-- observed 0, expected 2 --> |
| Three moves, with Dig in slot 3 | Swords Dance. Attack +2. | Dig. Attack 0. | [8d20fd09][game-8d20fd09] <!-- test moves::sleep_talk::uses_the_only_eligible_move_in_three_slots --> <!-- observed 0, expected 2 --> |
| Player. 2 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_two_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 2 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 3 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_two_moves_talk_in_2_dance_in_1 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 3 contains Dig. Dig fails. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_three_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_three_moves_talk_in_1_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_three_moves_talk_in_2_dance_in_1 --> <!-- observed Sleep Talk repeated at least three times --> |
| Player. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_three_moves_talk_in_2_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 2 contains Dig. Dig fails. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_three_moves_talk_in_3_dance_in_1 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Player. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 2. | Slot 2. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::player_three_moves_talk_in_3_dance_in_2 --> <!-- observed Sleep Talk repeated at least three times --> |
| Opponent. 2 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_two_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 2 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 3 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_two_moves_talk_in_2_dance_in_1 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 2. | Slot 2. Swords Dance. | Slot 3 contains Dig. Dig fails. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_three_moves_talk_in_1_dance_in_2 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 1. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_three_moves_talk_in_1_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 1. | Slot 1. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_three_moves_talk_in_2_dance_in_1 --> <!-- observed Sleep Talk repeated at least three times --> |
| Opponent. 3 moves. Sleep Talk in slot 2. Swords Dance in slot 3. | Slot 3. Swords Dance. | Slot 4 is empty. The game shows Sleep Talk twice and a miss. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_three_moves_talk_in_2_dance_in_3 --> <!-- observed Some("Sleep Talk!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 1. | Slot 1. Swords Dance. | Slot 2 contains Dig. Dig fails. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_three_moves_talk_in_3_dance_in_1 --> <!-- observed Some("Dig!"), expected Some("Swords Dance!") --> |
| Opponent. 3 moves. Sleep Talk in slot 3. Swords Dance in slot 2. | Slot 2. Swords Dance. | The game repeats Sleep Talk until the turn times out. | [8d20fd09][game-8d20fd09] <!-- test status::sleep_talk::opponent_three_moves_talk_in_3_dance_in_2 --> <!-- observed Sleep Talk repeated at least three times --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Four moves, with Dig and Fly in slots 3 and 4 | Sleep Talk selects Swords Dance. Attack increases by two stages. |
| The user is awake | Attack stays at stage 0. |
| Four moves on either side. All 12 pairs of slots per side. | Sleep Talk calls Swords Dance. Attack increases by two stages. Only Sleep Talk loses PP. |
| Swords Dance has 0 PP or 1 PP. | Sleep Talk can call Swords Dance. The PP of Swords Dance do not change. |
| Only Dig, Fly, and Metronome, Sketch, or Solar Beam are available. | Sleep Talk fails. |
| The user wakes on this turn. | Sleep Talk cannot increase Attack. |

The battle menus gave the same three selections.
The [selection loop](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/sleep_talk.asm) stops at the first empty slot.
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
| Zero friendship | 3 or 4 HP of damage for power 1. | 1 HP of damage. | [8d20fd09][game-8d20fd09] <!-- test moves::r#return::minimum_power_at_zero_friendship --> <!-- observed expected 3 or 4 HP for power 1, got 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Two friendship points | The damage is in the range of 3 to 4 HP. |
| 159 friendship points | The move has 101 power. |
| 160 or 255 friendship points | The move has 102 power. |

## Speed with effort value items

The [item descriptions](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/items/descriptions.asm#L1208-L1241) specify a Speed reduction.
The [Power item rule](https://bulbapedia.bulbagarden.net/wiki/Power_item#Effect) and the [Macho Brace rule](https://bulbapedia.bulbagarden.net/wiki/Macho_Brace#Effect) specify half Speed.
Mew has 120 Speed. Eevee has 75 Speed.
Both use Splash.
The [tests](../tests/battles/support/items.rs) check the effective Speed and the action order in separate battles.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| [Macho Brace](../tests/battles/items/macho_brace.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::macho_brace::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Macho Brace](../tests/battles/items/macho_brace.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::macho_brace::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Weight](../tests/battles/items/power_weight.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_weight::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Weight](../tests/battles/items/power_weight.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_weight::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Bracer](../tests/battles/items/power_bracer.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_bracer::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Bracer](../tests/battles/items/power_bracer.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_bracer::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Belt](../tests/battles/items/power_belt.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_belt::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Belt](../tests/battles/items/power_belt.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_belt::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Lens](../tests/battles/items/power_lens.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_lens::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Lens](../tests/battles/items/power_lens.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_lens::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Band](../tests/battles/items/power_band.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_band::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Band](../tests/battles/items/power_band.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_band::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |
| [Power Anklet](../tests/battles/items/power_anklet.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_anklet::halves_the_holders_speed --> <!-- observed 120, expected 60 --> |
| [Power Anklet](../tests/battles/items/power_anklet.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_anklet::the_holder_moves_after_eevee --> <!-- observed Player, expected Opponent --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew with no item | Speed is 120. Mew acts first. |
| Mew with Iron Ball | Eevee acts first. |
| Macho Brace after a win against Magikarp | The holder gets 2 Speed effort values. |
| Each Power item after a win against Magikarp | The holder gets 8 extra effort values for the applicable stat. The maximum is 252. |

The [item checks in `GetSpeed`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L386-L411) include Iron Ball, Quick Powder, and Choice Scarf.
There is no check for the seven items in the failure table.

## Dusk Ball

The target is a healthy [Eevee](https://www.polisheddex.app/pokemon/eevee) at full HP.
Its base catch rate is 45. The usual modified rate is 15.
The [tests](../tests/battles/bag/dusk_ball.rs) read the modified rate before the first shake.
[PolishedDex](https://www.polisheddex.app/items/duskball) specifies three times the usual rate in a cave, at night, or in the evening.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Outdoors at night | 45 | 15 | [8d20fd09][game-8d20fd09] <!-- test bag::dusk_ball::triples_the_rate_at_night --> <!-- observed Some(15), expected Some(45) --> |
| Outdoors in the evening | 45 | 15 | [8d20fd09][game-8d20fd09] <!-- test bag::dusk_ball::triples_the_rate_in_the_evening --> <!-- observed Some(15), expected Some(45) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Outdoors in the morning or in daylight | 15 |
| In a cave in daylight | 45 |

The [clock routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/rtc/rtc.asm#L1-L10) stores the [time code](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/constants/ram_constants.asm#L186-L192).
The trace gives 2 for night and 3 for the evening.
The [ball routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L510-L524) compares these codes with 4 and 8.
A local test build used 2 and 3. All five checks passed on that build.

## Love Ball

The [Love Ball rule](https://www.polisheddex.app/items/loveball) specifies an eightfold increase for the same species and opposite sexes.
The [tests](../tests/battles/bag/love_ball.rs) use the usual modified rate of 15 at full HP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Male Eevee against female Eevee | 120 | 15 | [8d20fd09][game-8d20fd09] <!-- test bag::love_ball::same_species_and_opposite_sexes_get_the_bonus --> <!-- observed Some(15), expected Some(120) --> |
| Female Eevee against male Eevee | 120 | 15 | [8d20fd09][game-8d20fd09] <!-- test bag::love_ball::the_female_player_can_also_get_the_bonus --> <!-- observed Some(15), expected Some(120) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Two male Eevee | 15 |
| Male Squirtle against female Eevee | 15 |
| Two Mew with no gender | 15 |

The [species check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L355-L386) compares a species bit with the full form byte of the target.
A local test build compared only the species bit on each side.
All five checks passed on that build.

## Level Ball

The [tests](../tests/battles/bag/level_ball.rs) use a level 10 Eevee at full HP.
The [standard Level Ball rule](https://bulbapedia.bulbagarden.net/wiki/Level_Ball#Effect) gives four times the usual rate at level 20.
It gives eight times the usual rate at level 40.
The [game description](https://www.polisheddex.app/items/levelball) does not give exact thresholds.
The intended thresholds in Polished Crystal need confirmation.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player at level 20 | 60 | 30 | [8d20fd09][game-8d20fd09] <!-- test bag::level_ball::exactly_twice_the_level_gives_four_times_the_rate --> <!-- observed Some(30), expected Some(60) --> |
| Player at level 21 | 60 | 30 | [8d20fd09][game-8d20fd09] <!-- test bag::level_ball::one_above_double_gives_four_times_the_rate --> <!-- observed Some(30), expected Some(60) --> |
| Player at level 40 | 120 | 60 | [8d20fd09][game-8d20fd09] <!-- test bag::level_ball::exactly_four_times_the_level_gives_eight_times_the_rate --> <!-- observed Some(60), expected Some(120) --> |
| Player at level 41 | 120 | 60 | [8d20fd09][game-8d20fd09] <!-- test bag::level_ball::level_41_gives_eight_times_the_rate_against_level_10 --> <!-- observed Some(60), expected Some(120) --> |
| Player at level 42 | 120 | 60 | [8d20fd09][game-8d20fd09] <!-- test bag::level_ball::level_42_gives_eight_times_the_rate_against_level_10 --> <!-- observed Some(60), expected Some(120) --> |
| Player at level 43 | 120 | 60 | [8d20fd09][game-8d20fd09] <!-- test bag::level_ball::level_43_gives_eight_times_the_rate_against_level_10 --> <!-- observed Some(60), expected Some(120) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Player at level 10 | 15 |
| Player at level 11 or 19 | 30 |
| Player at level 22 or 39 | 60 |
| Player at level 44 | 120 |

The [game routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L405-L422) divides the player level by two after each increase.
It stops at equal levels after each division.
A local test build accepted equality after the first increase.
All 12 checks passed on that build.

## Timer Ball

The [Timer Ball rule](https://www.polisheddex.app/items/timerball) gives a maximum multiplier of four after ten complete turns.
The [game change log](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L770) gives the increase for each turn.
The [tests](../tests/battles/bag/timer_ball.rs) use a healthy Eevee at full HP.
The test for a late turn sets the turn count on a copy of the emulator.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Turn 83, after 82 complete turns | 60 | 1 | [8d20fd09][game-8d20fd09] <!-- test bag::timer_ball::the_rate_stays_at_the_cap_after_82_turns --> <!-- observed 1, expected 60 --> |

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

The [routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L439-L454) adds 10 to three times the count of complete turns.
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
| Rod encounter | 60 | 75 | [8d20fd09][game-8d20fd09] <!-- test bag::lure_ball::quadruples_the_rate_with_a_rod --> <!-- observed Some(75), expected Some(60) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| On land | 15 |
| With Surf | 15 |

The [ball routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L296-L303) specifies a multiplier of five.
[Sun and Moon](https://bulbapedia.bulbagarden.net/wiki/Lure_Ball#Effect) also use five. Sword and Shield use four.
This difference can be a documentation error.

## Trainer potions

Each [trainer test](../tests/battles/ai/medicine.rs) starts at 1 HP. The player uses Splash.
The [item descriptions](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/items/descriptions.asm#L440-L448) specify the HP increase for each item.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Falkner uses Super Potion on Eevee. | 61 HP after a 60 HP increase. | 51 HP after a 50 HP increase. | [8d20fd09][game-8d20fd09] <!-- test ai::medicine::the_super_potion_restores_sixty_hp --> <!-- observed 51, expected 61 --> |
| Whitney uses Hyper Potion on Snorlax. | 121 HP after a 120 HP increase. | 201 HP after a 200 HP increase. | [8d20fd09][game-8d20fd09] <!-- test ai::medicine::the_hyper_potion_restores_120_hp --> <!-- observed 201, expected 121 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player uses a [Super Potion](../tests/battles/bag/super_potion.rs) at 10 HP. | The member has 70 HP. |
| The player uses a [Hyper Potion](../tests/battles/bag/hyper_potion.rs) at 10 HP. | The member has 130 HP. |
| The opponent uses Max Potion on Snorlax. | Snorlax has full HP. |
| Falkner and Whitney have a member at full HP. | Each trainer selects Dragon Rage. |

The [trainer decision](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/ai/items.asm#L357-L369) sets the correct increase.
The [item routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/ai/items.asm#L525-L533) then replaces 60 with 50 and 120 with 200.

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
| Charmander defeats Eevee with Ember. | Golem enters from slot 3. | Parasect enters from slot 2. | [8d20fd09][game-8d20fd09] <!-- test ai::reserves::fire_selects_resistant_golem_in_slot_three --> <!-- observed PARASECT, expected GOLEM --> |
| Squirtle defeats Eevee with Water Gun. | Parasect enters from slot 3. | Golem enters from slot 2. | [8d20fd09][game-8d20fd09] <!-- test ai::reserves::water_selects_resistant_parasect_in_slot_three --> <!-- observed GOLEM, expected PARASECT --> |
| Cal can switch before the attack. The seed is 1. | Cal selects Golem in slot 2. | Parasect uses Tackle. | [8d20fd09][game-8d20fd09] <!-- test ai::reserves::switches_out_of_a_double_weakness_for_a_resistant_target --> <!-- observed Some(Move(TACKLE)), expected Some(Switch(2)) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Golem is in slot 2 after Ember. | Golem enters the battle. |
| Parasect is in slot 2 after Water Gun. | Parasect enters the battle. |
| Cal has the same team. The seed is 2. | Parasect uses Tackle. |
| Cal has two Parasect with Tackle. The seed is 1. | The first Parasect stays in battle. |

The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/ai/switch.asm#L48-L65) reads the types from `wBaseType` after a call to `GetAbility`.
[GetAbility](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/home/pokemon.asm#L240-L284) keeps the previous base data.
The score can use the wrong types for a reserve.

**Local check**

A test build of [8d20fd09][game-8d20fd09] used `GetBaseData` for the species and form of each candidate.
All 41 selected AI tests for switches, moves, and status passed on that build.

## Maximum HP in the catch rate

The [capture tests](../tests/battles/capture/rate.rs) use a Poké Ball on a healthy level 100 target with 1 HP.
[Snorlax](https://www.polisheddex.app/pokemon/snorlax) has a base catch rate of 25.
[Blissey](https://www.polisheddex.app/pokemon/blissey) has a base catch rate of 30.
For these tests, the [formula](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L1-L8) is `floor((3 × maximum HP − 2) × base rate / (3 × maximum HP))`.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Snorlax has 461 maximum HP. | The rate is 24. | The rate is 25. | [8d20fd09][game-8d20fd09] <!-- test capture::rate::one_hp_with_an_odd_maximum_above_255_stays_below_the_base_rate --> <!-- observed Some(25), expected Some(24) --> |
| Snorlax has 461 maximum HP. The four rolls are 0, 0, 0, and 164. | The fourth check fails at the limit of 164. The battle continues. | The limit is 165. The game catches Snorlax. | [8d20fd09][game-8d20fd09] <!-- test capture::rate::odd_maximum_rejects_the_first_bad_shake --> <!-- observed Caught, expected InProgress --> |
| Blissey has 651 maximum HP. | The rate is 29. | The rate is 30. | [8d20fd09][game-8d20fd09] <!-- test capture::rate::one_hp_with_a_maximum_of_651_uses_the_full_divisor --> <!-- observed Some(30), expected Some(29) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Snorlax has 462 maximum HP. The last roll is 164. | The rate is 24. Snorlax escapes from the ball. |
| Snorlax has 461 or 462 maximum HP. The last roll is 163. | The game catches Snorlax. |
| Blissey has 652 maximum HP. | The rate is 29. |
| Snorlax has 235 maximum HP. | The rate is 24. |

The [division step](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L86-L111) reduces the maximum HP to one byte before division.
For 461 HP, it uses 230 as half of 461.
For 651 HP, it uses 162 as one quarter of 651.

A separate test build used the full maximum HP for division.
It kept the result in the same memory location as the original divider.
All 68 rate, shake, and critical capture checks in that comparison passed.
The reference game has no change.

## Critical capture at the rate limit

The [critical capture tests](../tests/battles/capture/critical.rs) use an Ultra Ball and a level 50 Magikarp with 95 maximum HP.
The player has 31 species in the Pokédex and has no Catch Charm.
The [game multiplier](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L127-L185) gives a critical capture limit of `floor(255 / 12) = 21`.
A roll must be less than this limit.
In all these tests, the game catches Magikarp without a random shake check.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Magikarp has 68 HP. The final catch rate is 255. | The critical capture limit is 21. | The critical capture limit is 22. | [8d20fd09][game-8d20fd09] <!-- test capture::critical::the_limit_above_the_rate_cap_stays_at_21 --> <!-- observed 22, expected 21 --> |
| Magikarp has 68 HP. The critical capture roll is 21. | The game selects a normal capture. | The game selects a critical capture. | [8d20fd09][game-8d20fd09] <!-- test capture::critical::roll_21_is_not_critical_at_68_hp --> <!-- observed assertion failed: !c.critical --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Magikarp has 71 HP. | The final catch rate is 255. The critical capture limit is 21. |
| Magikarp has 69 HP. The critical capture roll is 21. | The game selects a normal capture. |
| Magikarp has 68 or 71 HP. | The game skips all random shake checks. |

At 68 HP, the calculation gives 266 before the limit of 255.
The [critical capture routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/items/poke_balls.asm#L127-L137) puts the final rate three bytes after the start of the input for multiplication.
The previous result stays in that input.

A separate test build put the final rate in `hMultiplicand` before the critical capture check.
All 46 critical capture and shake checks passed in that build.
The reference game has no change.

## Heavy Boots and Toxic Spikes

The [tests](../tests/battles/hazards/boots.rs) use a grounded Bulbasaur.
The [Heavy-Duty Boots rule](https://bulbapedia.bulbagarden.net/wiki/Heavy-Duty_Boots#Effect) permits a grounded Poison type to remove Toxic Spikes.
The [hazard check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3383-L3405) returns before the type check if the new member has Heavy Boots.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Opponent sends Bulbasaur with Heavy Boots into one layer. | 0 layers remain. | 1 layer remains. | [8d20fd09][game-8d20fd09] <!-- test hazards::boots::a_grounded_poison_type_with_boots_removes_toxic_spikes --> <!-- observed 1, expected 0 --> |
| Player sends Bulbasaur with Heavy Boots into two layers. | 0 layers remain. | 2 layers remain. | [8d20fd09][game-8d20fd09] <!-- test hazards::boots::a_poison_type_with_boots_removes_both_layers --> <!-- observed 2, expected 0 --> |
| Magikarp enters after Bulbasaur with Heavy Boots. | Magikarp stays healthy. | Magikarp gets poison. | [8d20fd09][game-8d20fd09] <!-- test hazards::boots::the_next_member_stays_healthy_after_absorption_with_boots --> <!-- observed Poison, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Bulbasaur without boots enters one or two layers. | No layers remain. |
| Magikarp enters after Bulbasaur without boots. | Magikarp stays healthy. |
| Bulbasaur has an Air Balloon. | One layer remains. Magikarp gets poison on entry. |
| Bulbasaur has Heavy Boots. Both hazards are present. | Spikes cause no HP loss. |

In a local test build, a grounded Poison type with Heavy Boots could remove Toxic Spikes.
That build passed all 12 [Boots checks](../tests/battles/hazards/boots.rs).
The reference game has no such change.

## Synchronize and Toxic Spikes

The [tests](../tests/battles/hazards/synchronize.rs) use Abra with Synchronize and Eevee without a status condition.
The [Generation V rule](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Generation_V_onward) excludes poison from Toxic Spikes.
The [entry routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3375-L3379) sets C to 1.
The [status routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3479-L3498) then checks Synchronize.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Opponent sends Abra into one layer. | The player's Eevee stays healthy. | Eevee gets poison. | [8d20fd09][game-8d20fd09] <!-- test hazards::synchronize::one_layer_does_not_poison_the_opposing_lead --> <!-- observed Poison, expected Healthy --> |
| Player sends Abra into two layers. | The opponent's Eevee stays healthy. | Eevee gets bad poison. | [8d20fd09][game-8d20fd09] <!-- test hazards::synchronize::two_layers_do_not_return_bad_poison --> <!-- observed Toxic, expected Healthy --> |
| Roar brings Abra into one layer. | The user of Roar stays healthy. | Eevee gets poison. | [8d20fd09][game-8d20fd09] <!-- test hazards::synchronize::a_forced_switch_does_not_poison_the_roar_user --> <!-- observed Poison, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Magic Guard in each of the three cases. | Eevee stays healthy. |
| Abra has Synchronize and enters one or two layers. | Abra gets poison from one layer and bad poison from two layers. |
| Machop uses Toxic on Abra with Synchronize. | Machop gets bad poison. |
| Machop uses Toxic on Abra with Magic Guard. | Machop stays healthy. |

In the same local test build, Toxic Spikes used the status routine without Synchronize.
All 10 [Synchronize checks](../tests/battles/hazards/synchronize.rs) passed.
The reference game has no such change.

## Sheer Force and Rapid Spin

The [tests](../tests/battles/hazards/rapid_spin.rs) use Feraligatr with Sheer Force.
The [Generation VIII rule](https://bulbapedia.bulbagarden.net/wiki/Rapid_Spin_(move)#Generation_VIII) prevents both the Speed increase and the removal of these effects.
The [move script](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/effects.asm#L1839-L1861) has separate commands for Speed and removal.
The [removal command](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/rapid_spin.asm#L1-L45) has no check for Sheer Force.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Feraligatr hits with Rapid Spin after Spikes. | 1 layer remains. | 0 layers remain. | [8d20fd09][game-8d20fd09] <!-- test hazards::rapid_spin::sheer_force_leaves_spikes_on_the_field --> <!-- observed 0, expected 1 --> |
| Feraligatr hits with Rapid Spin after Toxic Spikes. | 1 layer remains. | 0 layers remain. | [8d20fd09][game-8d20fd09] <!-- test hazards::rapid_spin::sheer_force_leaves_toxic_spikes_on_the_field --> <!-- observed 0, expected 1 --> |
| Feraligatr hits with Rapid Spin after Leech Seed. | Leech Seed stays active. | Leech Seed ends. | [8d20fd09][game-8d20fd09] <!-- test hazards::rapid_spin::sheer_force_keeps_leech_seed_active --> <!-- observed Leech Seed ended after Rapid Spin with Sheer Force --> |
| Feraligatr hits with Rapid Spin after Wrap. | Wrap stays active. | Wrap ends. | [8d20fd09][game-8d20fd09] <!-- test hazards::rapid_spin::sheer_force_keeps_wrap_active --> <!-- observed Wrap ended after Rapid Spin with Sheer Force --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Feraligatr has Torrent in the same four cases. | Rapid Spin removes each effect. |
| Feraligatr has Sheer Force and hits with Rapid Spin. | The Speed stage stays at 0. |
| Feraligatr has Torrent and hits with Rapid Spin. | The Speed stage increases to +1. |
| The target uses Protect. | Toxic Spikes stay on the field. The Speed stage stays at 0. |

A separate local build skipped the removal command when the user had Sheer Force.
All 16 [Rapid Spin checks](../tests/battles/hazards/rapid_spin.rs) passed on that build.
The reference game has no such change.

## Magic Guard and bad poison

The [tests](../tests/battles/end_turn/poison.rs) use a badly poisoned Clefairy.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) prevents damage.
The bad poison counter must increase on each turn.
The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L594-L637) returns before the counter increases.
After a change of ability, the first damage is 9 HP in each test.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Magic Guard is active at the end of turn 1. | The counter is 1. | The counter is 0. | [8d20fd09][game-8d20fd09] <!-- test end_turn::poison::magic_guard_counts_bad_poison --> <!-- observed 0, expected 1 --> |
| Skill Swap removes Magic Guard on turn 2. | Clefairy loses 18 HP. | Clefairy loses 9 HP. | [8d20fd09][game-8d20fd09] <!-- test end_turn::poison::removal_of_magic_guard_on_turn_two_gives_double_damage --> <!-- observed 9, expected 18 --> |
| Neutralizing Gas stops Magic Guard on turn 3. | Clefairy loses 27 HP. | Clefairy loses 9 HP. | [8d20fd09][game-8d20fd09] <!-- test end_turn::poison::gas_on_turn_three_reveals_three_turns_of_bad_poison --> <!-- observed 9, expected 27 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Magic Guard is active for one turn. | Clefairy loses no HP. |
| Skill Swap or Neutralizing Gas stops Magic Guard on turn 1. | Clefairy loses 9 HP. |
| Clefairy has Cute Charm and bad poison. | The counter is 1 after the first turn. |
| Gliscor has Poison Heal and bad poison. | The counter increases to 15. It stays at 15 on turn 16. |

## Magic Guard and Black Sludge

The [tests](../tests/battles/end_turn/black_sludge.rs) give Black Sludge to Clefairy.
[Magic Guard prevents this damage](https://bulbapedia.bulbagarden.net/wiki/Black_Sludge#Effect).
The [item routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L471-L497) checks the type of the holder.
It does not check Magic Guard before it removes HP.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player has Clefairy with Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 18 HP. | [8d20fd09][game-8d20fd09] <!-- test end_turn::black_sludge::magic_guard_blocks_black_sludge_for_the_player --> <!-- observed 18, expected 0 --> |
| The opponent has Clefairy with Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 18 HP. | [8d20fd09][game-8d20fd09] <!-- test end_turn::black_sludge::magic_guard_blocks_black_sludge_for_the_opponent --> <!-- observed 18, expected 0 --> |
| The only player member has Magic Guard and 1 HP. | The battle continues. | The player loses. | [8d20fd09][game-8d20fd09] <!-- test end_turn::black_sludge::magic_guard_prevents_a_black_sludge_knockout --> <!-- observed Lost, expected InProgress --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm on either team. | Clefairy loses 18 HP. |
| The only player member has Cute Charm and 1 HP. | The player loses. |
| Zubat has Black Sludge and 50 HP. | Zubat recovers 1/16 of its maximum HP. |

## Magic Guard and trap duration

The [tests](../tests/battles/end_turn/trapping.rs) use Grip Claw for a constant duration.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) prevents damage from a trap.
The trap must have the same duration as the control with Cute Charm.
The [game routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L673-L703) returns before the counter decreases.
The counter stays at 7 on each of the seven turns with Wrap.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Wrap hits Clefairy with Magic Guard on turn 1. | The counter decreases from 7 to 6. | The counter stays at 7. | [8d20fd09][game-8d20fd09] <!-- test end_turn::trapping::wrap_counts_down_with_magic_guard --> <!-- observed 7, expected 6 --> |
| Fire Spin hits Clefairy with Magic Guard on turn 1. | The counter decreases from 7 to 6. | The counter stays at 7. | [8d20fd09][game-8d20fd09] <!-- test end_turn::trapping::fire_spin_counts_down_with_magic_guard --> <!-- observed 7, expected 6 --> |
| Whirlpool hits Clefairy with Magic Guard on turn 1. | The counter decreases from 7 to 6. | The counter stays at 7. | [8d20fd09][game-8d20fd09] <!-- test end_turn::trapping::whirlpool_counts_down_with_magic_guard --> <!-- observed 7, expected 6 --> |
| The opponent tries to switch after seven turns of Wrap. | The game permits a switch. | Wrap prevents the switch. | [8d20fd09][game-8d20fd09] <!-- test end_turn::trapping::magic_guard_can_switch_after_seven_turns --> <!-- observed Wrap still prevents a switch after seven turns --> |
| Wrap reaches the end of turn 7. | The game shows the release message. | The message does not appear. | [8d20fd09][game-8d20fd09] <!-- test end_turn::trapping::magic_guard_gets_a_release_message --> <!-- observed No release message on turn seven --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. | Each trap counter decreases from 7 to 6. |
| Wrap is active for six turns. | Neither Clefairy can switch. |
| Clefairy has Cute Charm after seven turns. | The game shows the release message and permits a switch. |
| Clefairy has Magic Guard on the first turn. | Each move hits. The trap causes no additional damage. |

## Damage on the last turn of a trap

The [tests](../tests/battles/end_turn/trap_damage.rs) measure HP loss after the direct hit.
Snorlax has 235 maximum HP.
Each turn of damage costs 29 HP.
The [move reference](https://www.psypokes.com/dex/techdex/035) specifies damage on each turn.
[Grip Claw](https://bulbapedia.bulbagarden.net/wiki/Grip_Claw#Effect) gives a duration of seven turns.

The [game routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L673-L736) releases the target before the last damage.
The table gives the total damage from the trap.
Confirm the intended number of damage applications for Polished Crystal.
These tests do not use Magic Guard.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Wrap lasts 4 turns. | 116 HP | 87 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::wrap_without_grip_claw_damages_for_4_turns --> <!-- observed 87, expected 116 --> |
| Wrap lasts 5 turns. | 145 HP | 116 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::wrap_without_grip_claw_damages_for_5_turns --> <!-- observed 116, expected 145 --> |
| Wrap lasts 7 turns with Grip Claw. | 203 HP | 174 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::wrap_with_grip_claw_damages_for_7_turns --> <!-- observed 174, expected 203 --> |
| Fire Spin lasts 4 turns. | 116 HP | 87 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::fire_spin_without_grip_claw_damages_for_4_turns --> <!-- observed 87, expected 116 --> |
| Fire Spin lasts 5 turns. | 145 HP | 116 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::fire_spin_without_grip_claw_damages_for_5_turns --> <!-- observed 116, expected 145 --> |
| Fire Spin lasts 7 turns with Grip Claw. | 203 HP | 174 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::fire_spin_with_grip_claw_damages_for_7_turns --> <!-- observed 174, expected 203 --> |
| Whirlpool lasts 4 turns. | 116 HP | 87 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::whirlpool_without_grip_claw_damages_for_4_turns --> <!-- observed 87, expected 116 --> |
| Whirlpool lasts 5 turns. | 145 HP | 116 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::whirlpool_without_grip_claw_damages_for_5_turns --> <!-- observed 116, expected 145 --> |
| Whirlpool lasts 7 turns with Grip Claw. | 203 HP | 174 HP | [8d20fd09][game-8d20fd09] <!-- test end_turn::trap_damage::whirlpool_with_grip_claw_damages_for_7_turns --> <!-- observed 174, expected 203 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Each move with a four-turn trap after turn 3. | Snorlax lost 87 HP. |
| Each move with a five-turn trap after turn 4. | Snorlax lost 116 HP. |
| Each move with Grip Claw after turn 6. | Snorlax lost 174 HP. |

## Prankster and Soundproof

The [tests](../tests/battles/order/soundproof.rs) use Murkrow with Prankster and Electrode with Soundproof.
Murkrow can inherit [Screech and Perish Song](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/pokemon/egg_moves.asm#L885-L894).
[Prankster](https://bulbapedia.bulbagarden.net/wiki/Prankster_(Ability)#Effect) increases the priority of a status move.
[Soundproof](https://bulbapedia.bulbagarden.net/wiki/Soundproof_(Ability)#Effect) must still prevent the effect of a sound move from the opponent.
The [Prankster branch](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2346-L2390) skips the Soundproof check.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player uses Screech. | The Defense stage of Electrode stays at 0. | The Defense stage decreases to −2. | [8d20fd09][game-8d20fd09] <!-- test order::soundproof::player_prankster_screech_cannot_bypass_soundproof --> <!-- observed -2, expected 0 --> |
| The player uses Perish Song. | The Perish count of Electrode stays at 0. | The Perish count is 3. | [8d20fd09][game-8d20fd09] <!-- test order::soundproof::player_prankster_perish_song_cannot_bypass_soundproof --> <!-- observed 3, expected 0 --> |
| The opponent uses Screech. | The Defense stage of Electrode stays at 0. | The Defense stage decreases to −2. | [8d20fd09][game-8d20fd09] <!-- test order::soundproof::opponent_prankster_screech_cannot_bypass_soundproof --> <!-- observed -2, expected 0 --> |
| The opponent uses Perish Song. | The Perish count of Electrode stays at 0. | The Perish count is 3. | [8d20fd09][game-8d20fd09] <!-- test order::soundproof::opponent_prankster_perish_song_cannot_bypass_soundproof --> <!-- observed 3, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Murkrow has Insomnia. Electrode has Soundproof. | The Defense stage and Perish count of Electrode stay at 0. |
| Electrode has Static. Murkrow has either ability. | Screech gives a Defense stage of −2. Perish Song gives a count of 3. |
| Murkrow has Prankster. Electrode has Soundproof. | The Perish count of Murkrow is 3. |

## Custap Berry before a move

The [tests](../tests/battles/order/custap.rs) give Eevee a Custap Berry at 32 of 130 HP.
Each holder selects a move.
The [item rule](https://bulbapedia.bulbagarden.net/wiki/Custap_Berry#Effect) requires consumption before a switch.
The item can change the order only within one priority group.

The [game](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L328-L342) calls the [item routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/home/battle.asm#L693-L766) only for equal priorities.
The first side to act is correct in these tests.
The failure is the item that remains in the slot.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Eevee uses Splash against Quick Attack. | Eevee eats the berry. | Eevee keeps the berry. | [8d20fd09][game-8d20fd09] <!-- test order::custap::eats_before_a_higher_priority_attack --> <!-- observed CUSTAP_BERRY, expected NO_ITEM --> |
| Eevee uses Quick Attack against Splash. | Eevee eats the berry. | Eevee keeps the berry. | [8d20fd09][game-8d20fd09] <!-- test order::custap::eats_before_a_lower_priority_move --> <!-- observed CUSTAP_BERRY, expected NO_ITEM --> |
| The opponent replaces Jolteon with Magikarp. | Eevee eats the berry. | Eevee keeps the berry. | [8d20fd09][game-8d20fd09] <!-- test order::custap::eats_when_the_other_team_switches --> <!-- observed CUSTAP_BERRY, expected NO_ITEM --> |
| The opponent sends in Ekans with Unnerve. | Eevee eats the berry. | Eevee keeps the berry. | [8d20fd09][game-8d20fd09] <!-- test order::custap::eats_before_an_opponent_with_unnerve_enters --> <!-- observed CUSTAP_BERRY, expected NO_ITEM --> |
| The opponent removes Ekans with Shed Skin. | Eevee eats the berry. | Eevee keeps the berry. | [8d20fd09][game-8d20fd09] <!-- test order::custap::shed_skin_permits_use_when_its_user_leaves --> <!-- observed CUSTAP_BERRY, expected NO_ITEM --> |
| The player switches. The opponent has the berry. | Eevee eats the berry. | Eevee keeps the berry. | [8d20fd09][game-8d20fd09] <!-- test order::custap::the_opponent_eats_before_a_player_switch --> <!-- observed CUSTAP_BERRY, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Both members use Quick Attack at 32 HP for Eevee. | Eevee eats the berry and moves first. |
| Eevee has 33 HP. | Eevee keeps the berry. |
| The opponent removes Ekans with Unnerve. | Eevee keeps the berry. Unnerve is active at the start of the turn. |

## Held items during two switches

The [switch tests](../tests/battles/order/switches.rs) use Jolteon and a slower Eevee.
Both sides select slot 2.
[Custap Berry](https://bulbapedia.bulbagarden.net/wiki/Custap_Berry#Effect) and [Lagging Tail](https://bulbapedia.bulbagarden.net/wiki/Lagging_Tail#Effect) change the order of moves.
The [game routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/home/battle.asm#L693-L793) also applies them when both teams switch.
The first snapshot must show slot 2 on the faster side.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Eevee has a Custap Berry at 32 of 130 HP. | Eevee keeps the berry. | Eevee eats the berry. | [8d20fd09][game-8d20fd09] <!-- test order::custap::the_holder_keeps_the_berry_when_both_teams_switch --> <!-- observed NO_ITEM, expected CUSTAP_BERRY --> |
| The player has Eevee with Custap Berry. | Jolteon leaves first. | Eevee leaves first. | [8d20fd09][game-8d20fd09] <!-- test order::switches::player_custap_cannot_speed_up_a_switch --> <!-- observed 1, expected 2 --> |
| The player has Jolteon with Lagging Tail. | Jolteon leaves first. | Eevee leaves first. | [8d20fd09][game-8d20fd09] <!-- test order::switches::player_lagging_tail_cannot_delay_a_switch --> <!-- observed 1, expected 2 --> |
| The opponent has Eevee with Custap Berry. | Jolteon leaves first. | Eevee leaves first. | [8d20fd09][game-8d20fd09] <!-- test order::switches::opponent_custap_cannot_speed_up_a_switch --> <!-- observed 1, expected 2 --> |
| The opponent has Jolteon with Lagging Tail. | Jolteon leaves first. | Eevee leaves first. | [8d20fd09][game-8d20fd09] <!-- test order::switches::opponent_lagging_tail_cannot_delay_a_switch --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Neither member has an item. | Jolteon leaves first on either side. |
| The slower Eevee has Lagging Tail. | Jolteon leaves first on either side. |
| Only the holder switches. | Eevee keeps the berry. |

## Lower evasion and accuracy abilities

In these [tests](../tests/battles/accuracy/evasion.rs), Shuckle has Contrary.
Double Team decreases its evasion by one stage.
The attacker then uses Focus Blast with a roll of 70.
[Keen Eye](https://bulbapedia.bulbagarden.net/wiki/Keen_Eye_(Ability)#Effect), [Illuminate](https://bulbapedia.bulbagarden.net/wiki/Illuminate_(Ability)#Effect), and [Mind’s Eye](https://bulbapedia.bulbagarden.net/wiki/Mind%27s_Eye_(Ability)#Effect) must ignore changes in evasion.
The [game code](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2050-L2074) uses the [Foresight rule](https://bulbapedia.bulbagarden.net/wiki/Foresight_(move)#Effect) for these abilities.
This rule ignores only an increase in evasion.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Pidgey has Keen Eye. | Focus Blast misses. The limit is 70. | Focus Blast hits. The limit is 93. | [8d20fd09][game-8d20fd09] <!-- test accuracy::evasion::keen_eye_ignores_an_evasion_drop --> <!-- observed 93, expected 70 --> |
| Starmie has Illuminate. | Focus Blast misses. The limit is 70. | Focus Blast hits. The limit is 93. | [8d20fd09][game-8d20fd09] <!-- test accuracy::evasion::illuminate_ignores_an_evasion_drop --> <!-- observed 93, expected 70 --> |
| Bloodmoon Ursaluna has Mind’s Eye. | Focus Blast misses. The limit is 70. | Focus Blast hits. The limit is 93. | [8d20fd09][game-8d20fd09] <!-- test accuracy::evasion::minds_eye_ignores_an_evasion_drop --> <!-- observed 93, expected 70 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Shuckle has Gluttony. Double Team increases its evasion. | All three abilities keep the limit at 70. Roll 69 hits. Roll 70 misses. |
| Shuckle has Contrary. The attacker has Big Pecks, Natural Cure, or Guts. | Focus Blast hits on roll 70. The limit is 93. |
| Shuckle has Contrary. Clefable has Unaware. | Focus Blast misses on roll 70. The limit is 70. |
| Foresight identifies a target with an evasion stage of −1. | Zap Cannon hits on roll 50. The limit is 66. |

A separate test build used the Foresight rule only for Foresight.
All 32 evasion checks passed in that build.

## Sunlight and move accuracy

The [weather tests](../tests/battles/accuracy/weather.rs) use [Dragonite](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/pokemon/evos_attacks.asm#L3240-L3262) with Sunny Day.
Golduck has Damp.
[Thunder](https://bulbapedia.bulbagarden.net/wiki/Thunder_(move)#Effect) and [Hurricane](https://bulbapedia.bulbagarden.net/wiki/Hurricane_(move)#Effect) have a base accuracy of 50 in sunlight.
The tests with [Mega Sol](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L104) give the same moves to Meganium to check the ability.
These tests do not check which moves Meganium can learn.

The [Thunder sequence](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/effects.asm#L2026-L2043) checks the hit before it changes the accuracy.
[Hurricane](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/moves.asm#L307) uses a different sequence.
The [common weather check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2295-L2317) has no adjustment for sunlight.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Thunder with Sunny Day. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::thunder_misses_on_50_in_sunlight --> <!-- observed 70, expected 50 --> |
| Thunder with Sunny Day and an accuracy stage of −1. | Roll 37 misses. The limit is 37. | Roll 37 hits. The limit is 52. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::thunder_uses_the_accuracy_drop_in_sunlight --> <!-- observed 52, expected 37 --> |
| Thunder with Mega Sol in clear weather. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::thunder_uses_the_sun_limit_with_mega_sol --> <!-- observed 70, expected 50 --> |
| Thunder with Mega Sol in rain. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::thunder_mega_sol_replaces_the_rain_bonus --> <!-- observed 70, expected 50 --> |
| Hurricane with Sunny Day. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::hurricane_misses_on_50_in_sunlight --> <!-- observed 70, expected 50 --> |
| Hurricane with Sunny Day and an accuracy stage of −1. | Roll 37 misses. The limit is 37. | Roll 37 hits. The limit is 52. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::hurricane_uses_the_accuracy_drop_in_sunlight --> <!-- observed 52, expected 37 --> |
| Hurricane with Mega Sol in clear weather. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::hurricane_uses_the_sun_limit_with_mega_sol --> <!-- observed 70, expected 50 --> |
| Hurricane with Mega Sol in rain. | Roll 50 misses. The limit is 50. | Roll 50 hits. The limit is 70. | [8d20fd09][game-8d20fd09] <!-- test accuracy::weather::hurricane_mega_sol_replaces_the_rain_bonus --> <!-- observed 70, expected 50 --> |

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

## Sturdy and Focus items

The [survival tests](../tests/battles/protection/survival.rs) give Sturdy to a level 5 Onix at full HP.
Gyarados has Moxie and uses Dragon Rage.
The hit would remove 40 HP.
[Sturdy](https://bulbapedia.bulbagarden.net/wiki/Sturdy_(Ability)#Effect) must save Onix before the game checks a Focus Sash.
The [ability](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L4659-L4676) also has priority over the [Focus Band](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L2260-L2288).

The [game](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2701-L2723) checks the item first.
The Focus Sash message confirms the cause of survival.
If the Focus Band fails, the game skips Sturdy.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player has Onix with a Focus Sash. | Onix has 1 HP and keeps the Focus Sash. | Onix has 1 HP. The game consumes the Focus Sash. | [8d20fd09][game-8d20fd09] <!-- test protection::survival::player_sturdy_preserves_the_sash --> <!-- observed NO_ITEM, expected FOCUS_SASH --> |
| The player has Onix with a Focus Band. | Sturdy saves Onix at 1 HP. | Onix faints at 0 HP. | [8d20fd09][game-8d20fd09] <!-- test protection::survival::player_sturdy_saves_the_band_holder --> <!-- observed 0, expected 1 --> |
| The opponent has Onix with a Focus Sash. | Onix has 1 HP and keeps the Focus Sash. | Onix has 1 HP. The game consumes the Focus Sash. | [8d20fd09][game-8d20fd09] <!-- test protection::survival::opponent_sturdy_preserves_the_sash --> <!-- observed NO_ITEM, expected FOCUS_SASH --> |
| The opponent has Onix with a Focus Band. | Sturdy saves Onix at 1 HP. | Onix faints at 0 HP. | [8d20fd09][game-8d20fd09] <!-- test protection::survival::opponent_sturdy_saves_the_band_holder --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Onix has Sturdy and no item. | Onix survives at 1 HP. |
| Onix has Rock Head and a Focus Sash. | The game consumes the Focus Sash. Onix has 1 HP. |
| Gyarados has Mold Breaker. Onix has Sturdy and a Focus Sash. | The Focus Sash saves Onix. The game consumes the item. |
| Onix has Sturdy and a Focus Band at 2 HP. | Byte 29 saves Onix. Byte 30 lets Onix faint. Onix keeps the band in both tests. |
| Onix uses Endure at full HP. | Onix has 1 HP and keeps the Focus Sash. |

In a separate build, the game checked Sturdy before the two items.
All 43 survival checks passed in that build.

## Roar and Protect

In the [tests](../tests/battles/protection/roar.rs), Octillery has Sniper and uses Protect.
Eevee uses Roar.
A healthy Magikarp is in slot 2.
The [game features](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#L35) specify Generation VI move attributes.
In [Generation VI](https://bulbapedia.bulbagarden.net/wiki/Roar_(move)#Effect), Roar can force a switch through Protect.
The [hit check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L1961-L2016) applies Protect before the exception for Roar.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player uses Protect. | Magikarp in slot 2 replaces Octillery. | Octillery stays in slot 1. The game shows the Protect message. | [8d20fd09][game-8d20fd09] <!-- test protection::roar::player_protect_does_not_prevent_roar --> <!-- observed 1, expected 2 --> |
| The opponent uses Protect. | Magikarp in slot 2 replaces Octillery. | Octillery stays in slot 1. The game shows the Protect message. | [8d20fd09][game-8d20fd09] <!-- test protection::roar::opponent_protect_does_not_prevent_roar --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery has Sniper and uses Splash or Endure. | Magikarp replaces Octillery. |
| Octillery has Suction Cups and uses Splash or Protect. | Octillery stays in slot 1. |

A separate build omitted the Protect check only for Roar.
All 10 Roar checks and 26 direct move checks passed in that build.

## Parental Bond after a substitute breaks

In these [tests](../tests/battles/hits/substitute.rs), Kangaskhan has [Parental Bond](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)#Effect).
The first strike breaks the substitute.
Seismic Toss and Night Shade must remove HP equal to the level of the user.
Super Fang must remove half the current HP.
The [substitute routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4768-L4800) clears the move effect.
The [second damage calculation](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4542-L4569) then uses the power field, which is 1.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| The player uses Seismic Toss at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::parental_bond_reaches_the_holder_after_the_break --> <!-- observed 1, expected 50 --> |
| The opponent uses Seismic Toss at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::opponent_seismic_toss_reaches_the_holder_after_the_break --> <!-- observed 1, expected 50 --> |
| Seismic Toss at level 32 breaks the 32 HP substitute. | The second strike removes 32 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::seismic_toss_uses_its_level_after_an_exact_break --> <!-- observed 1, expected 32 --> |
| Seismic Toss at level 33 breaks the 32 HP substitute. | The second strike removes 33 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::seismic_toss_uses_its_level_one_above_the_break --> <!-- observed 1, expected 33 --> |
| The player uses Night Shade at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::night_shade_uses_its_level_after_a_break --> <!-- observed 1, expected 50 --> |
| The opponent uses Night Shade at level 50. | The second strike removes 50 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::opponent_night_shade_uses_its_level_after_a_break --> <!-- observed 1, expected 50 --> |
| The player uses Super Fang. Eevee has 98 HP. | The second strike removes 49 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::player_super_fang_halves_hp_after_the_break --> <!-- observed 1, expected 49 --> |
| The opponent uses Super Fang. Eevee has 98 HP. | The second strike removes 49 HP. | The second strike removes 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::opponent_super_fang_halves_hp_after_the_break --> <!-- observed 1, expected 49 --> |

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
The [post-hit routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3256-L3268) returns if a substitute remains.
The game does not reach the [second strike check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3406-L3428).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Seismic Toss at level 31 hits the 32 HP substitute. | Two strikes break the substitute. Eevee keeps 98 HP. | One strike leaves the substitute at 1 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::one_point_short_of_a_break_keeps_the_second_toss_on_the_substitute --> <!-- observed 1, expected 2 --> |
| The player uses Tackle at level 15. | Two strikes hit the substitute. | One strike hits the substitute. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::player_tackle_hits_an_intact_substitute_twice --> <!-- observed 1, expected 2 --> |
| The opponent uses Tackle at level 15. | Two strikes hit the substitute. | One strike hits the substitute. | [8d20fd09][game-8d20fd09] <!-- test hits::substitute::opponent_tackle_hits_an_intact_substitute_twice --> <!-- observed 1, expected 2 --> |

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
| Double Kick and Oran Berry, 76 to 86 HP | No change to Sp. Atk. | +1 stage | [8d20fd09][game-8d20fd09] <!-- test hits::recovery::double_kick_uses_hp_after_the_last_oran_berry --> <!-- observed 1, expected 0 --> |
| Double Kick and Sitrus Berry, 76 to 117 HP | No change to Sp. Atk. | +1 stage | [8d20fd09][game-8d20fd09] <!-- test hits::recovery::double_kick_uses_hp_after_the_last_sitrus_berry --> <!-- observed 1, expected 0 --> |
| Parental Bond, Dragon Rage, and Sitrus Berry, 82 to 123 HP | No change to Sp. Atk. | +1 stage | [8d20fd09][game-8d20fd09] <!-- test hits::recovery::sitrus_berry_on_hit_two_can_prevent_berserk --> <!-- observed 1, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Double Kick without a Berry | Moltres has 76 HP. Sp. Atk increases by one stage. |
| Sitrus Berry after the first kick | Moltres has 111 HP after both kicks. Sp. Atk does not change. |
| Sitrus Berry after Tackle | The single hit activates Berserk. Moltres has 112 HP after the Berry. |
| Sitrus Berry after the first hit of Dragon Rage | At 82 final HP, Sp. Atk increases once. At 83 final HP, it does not change. |

[The HP check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L1780-L1820) occurs before the game uses the Berry.
[The last hit](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L569-L586) uses the result of that check.
All 34 item tests in this group passed in a separate build with a final HP check.

## Effects after substitute damage

The [contact tests](../tests/battles/hits/contact.rs) and [item tests](../tests/battles/hits/shield.rs) use Seismic Toss or Night Shade.
The holder loses no HP when the substitute breaks.
The attack makes no [contact](https://bulbapedia.bulbagarden.net/wiki/Contact) with the holder.
An [Air Balloon](https://bulbapedia.bulbagarden.net/wiki/Air_Balloon) must pop even if the substitute stays in place.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Seismic Toss breaks the substitute in front of Iron Barbs. | Mew loses 0 HP. | Mew loses 21 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::contact::a_broken_substitute_prevents_iron_barbs --> <!-- observed 21, expected 0 --> |
| Seismic Toss breaks the substitute in front of Rocky Helmet. | Mew loses 0 HP. | Mew loses 29 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::contact::a_broken_substitute_prevents_rocky_helmet --> <!-- observed 29, expected 0 --> |
| Seismic Toss and Tangling Hair | No change to the Speed of Mew. | −1 stage | [8d20fd09][game-8d20fd09] <!-- test hits::shield::tangling_hair_stays_inactive_with_a_broken_substitute --> <!-- observed -1, expected 0 --> |
| Night Shade and Rattled | No change to the Speed of Magikarp. | +1 stage | [8d20fd09][game-8d20fd09] <!-- test hits::shield::rattled_stays_inactive_with_a_broken_substitute --> <!-- observed 1, expected 0 --> |
| Seismic Toss and Jaboca Berry | Mew loses 0 HP. | Mew loses 21 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::shield::jaboca_stays_inactive_with_a_broken_substitute --> <!-- observed 21, expected 0 --> |
| Night Shade and Rowap Berry | Mew loses 0 HP. | Mew loses 21 HP. | [8d20fd09][game-8d20fd09] <!-- test hits::shield::rowap_stays_inactive_with_a_broken_substitute --> <!-- observed 21, expected 0 --> |
| Seismic Toss leaves 12 HP on the substitute. | The Air Balloon pops. | Eevee keeps the Air Balloon. | [8d20fd09][game-8d20fd09] <!-- test hits::shield::air_balloon_pops_with_an_intact_substitute --> <!-- observed AIR_BALLOON, expected NO_ITEM --> |

| Control that passed | Expected and actual result |
| --- | --- |
| A substitute stays in place after the hit. | Both Speed values stay the same. Mew loses no HP. The two Berries stay with their holders. |
| The same attacks hit the holders directly. | All six effects activate. Each Berry is consumed. |
| Seismic Toss breaks the substitute in front of Eevee. | The Air Balloon pops. |
| Earthquake misses the target with the Air Balloon. | The Air Balloon stays in place. |

[The game](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3256-L3293) checks for a substitute after damage.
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
| Rain Dance from 7 PP | 5 PP | 6 PP | [8d20fd09][game-8d20fd09] <!-- test locks::pressure::rain_dance_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Sunny Day from 7 PP | 5 PP | 6 PP | [8d20fd09][game-8d20fd09] <!-- test locks::pressure::sunny_day_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Hail from 14 PP | 12 PP | 13 PP | [8d20fd09][game-8d20fd09] <!-- test locks::pressure::hail_costs_two_pp_against_pressure --> <!-- observed 13, expected 12 --> |
| Sandstorm from 14 PP | 12 PP | 13 PP | [8d20fd09][game-8d20fd09] <!-- test locks::pressure::sandstorm_costs_two_pp_against_pressure --> <!-- observed 13, expected 12 --> |
| Trick Room from 7 PP | 5 PP | 6 PP | [8d20fd09][game-8d20fd09] <!-- test locks::pressure::trick_room_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |
| Haze from 42 PP | 40 PP | 41 PP | [8d20fd09][game-8d20fd09] <!-- test locks::pressure::haze_costs_two_pp_against_pressure --> <!-- observed 41, expected 40 --> |
| Perish Song from 7 PP | 5 PP | 6 PP | [8d20fd09][game-8d20fd09] <!-- test locks::pressure::perish_song_costs_two_pp_against_pressure --> <!-- observed 6, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The same seven moves against Insomnia | Each costs 1 PP. |
| Spikes, Toxic Spikes, and Growl against Pressure | Each costs 2 PP. |
| Aqua Tail misses or hits Protect against Pressure. | Aqua Tail costs 2 PP. |
| Swords Dance, Reflect, and Recover against Pressure | Each costs 1 PP. |
| Tackle starts with 1 PP against Pressure. | Tackle hits. The PP count stops at 0. |

The scripts for [Haze and Trick Room](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/effects.asm#L1060-L1086) omit the `hastarget` command.
The same omission occurs in [three field moves](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/effects.asm#L1602-L1621) and [two weather moves](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/effects.asm#L1892-L1905).
This command [checks Pressure](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L1113-L1152).
All 58 tests in this group passed when a separate build included the command for those moves.

## Choice lock before the first move

**Rule to confirm.** The [item text](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/items/descriptions.asm#L1178-L1191) and [ability text](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/abilities/descriptions.asm#L895-L897) do not specify when the lock starts.
These [tests](../tests/battles/locks/choice.rs) use the order in Pokémon Showdown.
Its [action routine](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L295-L329) checks interruptions before the [move event](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L476).
The [Choice items](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L969-L1031) and [Gorilla Tactics](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L1644-L1662) use that event for the lock.

Primeape selects Tackle for the first time.
The interruption prevents the attack.
Primeape keeps all PP for both moves.
The table gives the available moves on the next turn.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Choice Band, player, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::player_band_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Band, opponent, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::opponent_band_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Band, player, full paralysis | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::band_permits_another_move_after_full_paralysis --> <!-- observed 1, expected 2 --> |
| Choice Band, opponent, freeze | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::band_permits_another_move_after_freeze_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Band, player, flinch | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::player_band_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |
| Choice Band, opponent, flinch | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::opponent_band_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |
| Choice Specs, player, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::player_specs_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Specs, opponent, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::opponent_specs_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Scarf, player, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::player_scarf_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Choice Scarf, opponent, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::opponent_scarf_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, player, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::player_gorilla_tactics_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, opponent, sleep | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::opponent_gorilla_tactics_permits_another_move_after_sleep_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, player, full paralysis | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::gorilla_tactics_permits_another_move_after_full_paralysis --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, opponent, freeze | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::gorilla_tactics_permits_another_move_after_freeze_stops_the_first --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, player, flinch | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::player_gorilla_tactics_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |
| Gorilla Tactics, opponent, flinch | Water Gun or Tackle | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::choice::opponent_gorilla_tactics_permits_another_move_after_a_flinch --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Primeape wakes up or thaws before the attack. | Tackle uses 1 PP. Only Tackle is available. |
| The paralysis or flinch check permits the attack. | Only Tackle is available. |
| Aqua Tail hits, misses, or hits Protect. | Only Aqua Tail is available. |

The game records the [player selection](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L5186-L5198) and [opponent selection](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L5860-L5871) before the attack.
A separate build set the lock after PP use.
All 102 tests for Choice, Encore, Disable, and the interaction of restrictions passed in that build.

## Struggle recoil

[The tests](../tests/battles/locks/struggle.rs) set all PP to zero.
The [reference calculation](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L1369-L1379) rounds one quarter of maximum HP to the nearest integer.
It rounds a half point up.
The [game calculation](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/home/battle.asm#L175-L190) discards the fraction.
Confirm the intended rule for the [Struggle routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5957-L5959).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player with 130 maximum HP | Lose 33 HP. | Lose 32 HP. | [8d20fd09][game-8d20fd09] <!-- test locks::struggle::player_recoil_rounds_up_at_half_hp --> <!-- observed 32, expected 33 --> |
| Player with 131 maximum HP | Lose 33 HP. | Lose 32 HP. | [8d20fd09][game-8d20fd09] <!-- test locks::struggle::player_recoil_rounds_up_at_three_quarters --> <!-- observed 32, expected 33 --> |
| Opponent with 130 maximum HP | Lose 33 HP. | Lose 32 HP. | [8d20fd09][game-8d20fd09] <!-- test locks::struggle::opponent_recoil_rounds_up_at_half_hp --> <!-- observed 32, expected 33 --> |
| Opponent with 131 maximum HP | Lose 33 HP. | Lose 32 HP. | [8d20fd09][game-8d20fd09] <!-- test locks::struggle::opponent_recoil_rounds_up_at_three_quarters --> <!-- observed 32, expected 33 --> |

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
The [tests](../tests/battles/locks/exchange.rs) check that each member has the correct item.
The table gives the moves available on the next turn.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player receives Choice Band after Tackle. | Tackle or Water Gun | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::player_band_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Player uses Trick to get Choice Band. | Trick or Water Gun | Trick only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::player_trick_does_not_lock_itself_when_it_takes_the_band --> <!-- observed 1, expected 2 --> |
| Player receives Choice Scarf after Tackle. | Tackle or Water Gun | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::player_scarf_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Player uses Trick to get Choice Scarf. | Trick or Water Gun | Trick only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::player_trick_does_not_lock_itself_when_it_takes_the_scarf --> <!-- observed 1, expected 2 --> |
| Player receives Choice Specs after Tackle. | Tackle or Water Gun | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::player_specs_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Player uses Trick to get Choice Specs. | Trick or Water Gun | Trick only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::player_trick_does_not_lock_itself_when_it_takes_the_specs --> <!-- observed 1, expected 2 --> |
| Opponent receives Choice Band after Tackle. | Tackle or Water Gun | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::opponent_band_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Opponent uses Trick to get Choice Band. | Trick or Water Gun | Trick only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::opponent_trick_does_not_lock_itself_when_it_takes_the_band --> <!-- observed 1, expected 2 --> |
| Opponent receives Choice Scarf after Tackle. | Tackle or Water Gun | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::opponent_scarf_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Opponent uses Trick to get Choice Scarf. | Trick or Water Gun | Trick only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::opponent_trick_does_not_lock_itself_when_it_takes_the_scarf --> <!-- observed 1, expected 2 --> |
| Opponent receives Choice Specs after Tackle. | Tackle or Water Gun | Tackle only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::opponent_specs_received_after_tackle_allows_water_gun --> <!-- observed 1, expected 2 --> |
| Opponent uses Trick to get Choice Specs. | Trick or Water Gun | Trick only | [8d20fd09][game-8d20fd09] <!-- test locks::exchange::opponent_trick_does_not_lock_itself_when_it_takes_the_specs --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew gives the item to Eevee before Tackle. | Eevee can use only Tackle. |
| Trick gives Leftovers to the user. | Trick and Water Gun are available. |
| Knock Off or Trick removes the Choice Band. | The former holder can select a different move. |

The [item exchange](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/trick.asm#L28-L59) keeps the move selection from before the exchange.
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
| Player selects Splash after Rage. | Attack increases by one stage. | Attack stays at 0 stages. | [8d20fd09][game-8d20fd09] <!-- test locks::rage::player_quick_attack_reaches_rage_before_splash --> <!-- observed 0, expected 1 --> |
| Opponent selects Splash after Rage. | Attack increases by one stage. | Attack stays at 0 stages. | [8d20fd09][game-8d20fd09] <!-- test locks::rage::opponent_quick_attack_reaches_rage_before_splash --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Quick Attack hits before the first use of Rage. | Attack stays at 0 stages. |
| Quick Attack hits before the second use of Rage. | Attack increases by one stage. |
| Tackle hits after Splash. | Attack stays at 0 stages. |
| Double Kick hits twice after Rage. | Attack increases by two stages. The game shows two messages. |

The game clears Rage during [player selection](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L528-L534) and [opponent selection](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L5880-L5887).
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
| Player uses Baton Pass. Check the count. | The count is 1. | The count is 2. | [8d20fd09][game-8d20fd09] <!-- test switches::status::player_baton_pass_starts_a_new_toxic_count --> <!-- observed 2, expected 1 --> |
| Player uses Baton Pass. Check the HP loss. | Magikarp loses 5 HP. | Magikarp loses 10 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::status::player_baton_pass_starts_at_one_sixteenth_after_poison --> <!-- observed 10, expected 5 --> |
| Opponent uses Baton Pass. Check the count. | The count is 1. | The count is 2. | [8d20fd09][game-8d20fd09] <!-- test switches::status::opponent_baton_pass_starts_a_new_toxic_count --> <!-- observed 2, expected 1 --> |
| Opponent uses Baton Pass. Check the HP loss. | Magikarp loses 5 HP. | Magikarp loses 10 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::status::opponent_baton_pass_starts_at_one_sixteenth_after_poison --> <!-- observed 10, expected 5 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew has bad poison. Use a normal switch. | The count is 1. Magikarp loses 5 HP. |
| Mew is healthy. Use Baton Pass. | The count is 1. Magikarp loses 5 HP. |
| Magikarp is healthy. Mew has bad poison. Use Baton Pass. | Magikarp stays healthy and loses no HP. |

[Baton Pass](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L1199-L1230) skips the reset of the [player count](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3265-L3273) and the [opponent count](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3083-L3092).
The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L606-L640) then increases the previous count.
A separate build reset this count on entry.
All 50 status and transfer tests passed in that build.

## A trap after the opponent leaves

In the [tests](../tests/battles/switches/traps.rs), the opponent traps Eevee on turn 1.
The opponent then uses Baton Pass.
The [binding effect](https://bulbapedia.bulbagarden.net/wiki/Bound#Generation_II) must end when its source leaves.
The HP check measures only the loss at the end of turn 2.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Wrap. Check the next switch. | The player can switch. | The game refuses the switch. | [8d20fd09][game-8d20fd09] <!-- test switches::traps::player_wrap_ends_when_the_source_uses_baton_pass --> <!-- observed false, expected true --> |
| Wrap. Check the HP loss. | Eevee loses no HP. | Eevee loses 16 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::traps::player_wrap_damage_ends_when_the_source_uses_baton_pass --> <!-- observed 16, expected 0 --> |
| Fire Spin. Check the next switch. | The player can switch. | The game refuses the switch. | [8d20fd09][game-8d20fd09] <!-- test switches::traps::player_fire_spin_ends_when_the_source_uses_baton_pass --> <!-- observed false, expected true --> |
| Fire Spin. Check the HP loss. | Eevee loses no HP. | Eevee loses 16 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::traps::player_fire_spin_damage_ends_when_the_source_uses_baton_pass --> <!-- observed 16, expected 0 --> |
| Whirlpool. Check the next switch. | The player can switch. | The game refuses the switch. | [8d20fd09][game-8d20fd09] <!-- test switches::traps::player_whirlpool_ends_when_the_source_uses_baton_pass --> <!-- observed false, expected true --> |
| Whirlpool. Check the HP loss. | Eevee loses no HP. | Eevee loses 16 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::traps::player_whirlpool_damage_ends_when_the_source_uses_baton_pass --> <!-- observed 16, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player sets the trap and uses Baton Pass. | The opponent can switch and loses no HP at the end of the turn. |
| The opponent sets the trap and uses a normal switch. | The player can switch. |
| The opponent sets the trap and uses U-turn. | The player loses no HP at the end of the turn. |
| The opponent sets the trap and stays in battle. | The game refuses the switch. |

The [player routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3206-L3211) clears the trap on the opponent.
The [opponent routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L1400-L1425) does not clear the trap on the player.
A separate build also cleared the trap on the player when the opponent sent out a replacement.
All 96 trap tests in this group passed in that build.

## Binding moves against a substitute

The [tests](../tests/battles/switches/binding.rs) use Machop with No Guard.
Mew creates a substitute before the attack.
The [substitute](https://bulbapedia.bulbagarden.net/wiki/Substitute_(doll)#Effects) must take the [direct damage](https://pokemon.neoseeker.com/wiki/Substitute).
It must prevent the trap.
The failed checks count direct hits only.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses Substitute before Wrap. | One hit damages the substitute. | No hit occurs. The move fails. | [8d20fd09][game-8d20fd09] <!-- test switches::binding::player_wrap_damages_the_substitute --> <!-- observed 0, expected 1 --> |
| Player uses Substitute before Fire Spin. | One hit damages the substitute. | No hit occurs. The move fails. | [8d20fd09][game-8d20fd09] <!-- test switches::binding::player_fire_spin_damages_the_substitute --> <!-- observed 0, expected 1 --> |
| Player uses Substitute before Whirlpool. | One hit damages the substitute. | No hit occurs. The move fails. | [8d20fd09][game-8d20fd09] <!-- test switches::binding::player_whirlpool_damages_the_substitute --> <!-- observed 0, expected 1 --> |
| Opponent uses Substitute before Wrap. | One hit damages the substitute. | No hit occurs. The move fails. | [8d20fd09][game-8d20fd09] <!-- test switches::binding::opponent_wrap_damages_the_substitute --> <!-- observed 0, expected 1 --> |
| Opponent uses Substitute before Fire Spin. | One hit damages the substitute. | No hit occurs. The move fails. | [8d20fd09][game-8d20fd09] <!-- test switches::binding::opponent_fire_spin_damages_the_substitute --> <!-- observed 0, expected 1 --> |
| Opponent uses Substitute before Whirlpool. | One hit damages the substitute. | No hit occurs. The move fails. | [8d20fd09][game-8d20fd09] <!-- test switches::binding::opponent_whirlpool_damages_the_substitute --> <!-- observed 0, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use Splash in place of Substitute. | One hit damages Mew and starts the trap. |
| Check only the trap after a hit attempt against the substitute. | The trap count stays at 0. |
| Use Crobat with Infiltrator. | Mew loses HP from the trap behind the substitute. |
| Create a substitute after the trap starts. | The new substitute releases Mew. |

An [early check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2192-L2210) stops the move before the direct hit.
A separate build removed this check for binding moves.
The [later check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5866-L5881) prevented the trap after the hit.
All 72 binding tests passed in that build.

## Move history after Baton Pass

In the [tests](../tests/battles/switches/history.rs), the opponent uses Baton Pass before the player acts.
The replacement has not used a move.
[Disable](https://bulbapedia.bulbagarden.net/wiki/Disable_(move)#Effect) and [Encore](https://bulbapedia.bulbagarden.net/wiki/Encore_(move)#Effect) must fail.
[Sketch](https://bulbapedia.bulbagarden.net/wiki/Sketch_(move)#Effect) must stay in the move list.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Disable against Mew. Baton Pass is in slot 2. | No move has a restriction. | The game applies Disable to Baton Pass. | [8d20fd09][game-8d20fd09] <!-- test switches::history::opponent_disable_cannot_select_the_previous_members_baton_pass --> <!-- observed Some(BATON_PASS), expected None --> |
| Disable against Eevee. Baton Pass is in slot 1. | No move has a restriction. | The game applies Disable to Baton Pass. | [8d20fd09][game-8d20fd09] <!-- test switches::history::opponent_a_different_slot_cannot_inherit_disable --> <!-- observed Some(BATON_PASS), expected None --> |
| Encore against Mew. Baton Pass is in slot 2. | No move has a restriction. | The game applies Encore to Baton Pass. | [8d20fd09][game-8d20fd09] <!-- test switches::history::opponent_encore_cannot_select_the_previous_members_baton_pass --> <!-- observed Some(BATON_PASS), expected None --> |
| Encore against Eevee. Baton Pass is in slot 1. | No move has a restriction. | The game applies Encore to Baton Pass. | [8d20fd09][game-8d20fd09] <!-- test switches::history::opponent_a_different_slot_cannot_inherit_encore --> <!-- observed Some(BATON_PASS), expected None --> |
| Sketch against Eevee. Eevee knows only Tackle. | Smeargle keeps Sketch. | Smeargle learns Baton Pass. | [8d20fd09][game-8d20fd09] <!-- test switches::history::opponent_sketch_cannot_copy_a_departing_members_baton_pass --> <!-- observed BATON_PASS, expected SKETCH --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The player uses Baton Pass first. | Disable and Encore have no effect. Smeargle keeps Sketch. |
| The opponent uses U-turn or Volt Switch first. | Disable and Encore have no effect. Smeargle keeps Sketch. |
| The opponent uses Splash and stays in battle. | Sketch copies Splash. |
| Eevee does not know Baton Pass. | Disable and Encore have no effect. |

The [player routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3199-L3206) clears both last moves.
The [normal opponent reset](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L3072-L3078) also clears them.
Baton Pass skips that reset.
[Disable and Encore](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/encore_disable.asm#L19-L37) and [Sketch](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/sketch.asm#L21-L33) read the old value.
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
| Player uses Tackle. Check the Eject Button. | The holder keeps the Eject Button. | The holder loses the Eject Button. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::player_eject_button_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected EJECT_BUTTON --> |
| Player uses Seismic Toss for 42 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::player_eject_button_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Player uses Seismic Toss for 43 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::player_eject_button_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |
| Player uses Tackle. Check the Red Card. | The holder keeps the Red Card. | The holder loses the Red Card. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::player_red_card_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected RED_CARD --> |
| Player uses Seismic Toss for 42 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::player_red_card_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Player uses Seismic Toss for 43 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::player_red_card_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |
| Opponent uses Tackle. Check the Eject Button. | The holder keeps the Eject Button. | The holder loses the Eject Button. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::opponent_eject_button_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected EJECT_BUTTON --> |
| Opponent uses Seismic Toss for 42 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::opponent_eject_button_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Opponent uses Seismic Toss for 43 HP. Check the Eject Button. | The holder stays in slot 1. | Slot 2 replaces the holder. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::opponent_eject_button_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |
| Opponent uses Tackle. Check the Red Card. | The holder keeps the Red Card. | The holder loses the Red Card. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::opponent_red_card_does_not_activate_on_a_substitute --> <!-- observed NO_ITEM, expected RED_CARD --> |
| Opponent uses Seismic Toss for 42 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::opponent_red_card_does_not_switch_with_one_substitute_hp_left --> <!-- observed 2, expected 1 --> |
| Opponent uses Seismic Toss for 43 HP. Check the Red Card. | The attacker stays in slot 1. | Slot 2 replaces the attacker. | [8d20fd09][game-8d20fd09] <!-- test switches::activation::opponent_red_card_does_not_switch_when_the_substitute_breaks --> <!-- observed 2, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Tackle hits the holder directly. | The item activates. |
| Crobat has Infiltrator. Seismic Toss hits the holder directly. | The item activates. The substitute takes no damage. |
| The holder faints from the hit. | The holder keeps the item. |
| There is no live replacement. | The holder keeps the item. |

The [item check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3770-L3781) does not test which target took the damage.
A separate build skipped this check for hits on a substitute.
All 56 activation tests passed in that build.

## Eject Button after a switch move

In the [tests](../tests/battles/switches/precedence.rs), Octillery hits Snorlax with a switch move.
Snorlax survives.
Both teams have one reserve.
The [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect) must activate and replace Snorlax.
The tests use the [Generation VII item rules](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L752) for Octillery.
Confirm the intended rule for the attacker.

Generation IX permits both members to switch.
The holder must switch under either rule.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses U-turn. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_eject_button_is_consumed_after_u_turn --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Player uses U-turn. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_eject_button_replaces_the_target_after_u_turn --> <!-- observed 1, expected 2 --> |
| Player uses U-turn. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_eject_button_keeps_the_u_turn_user_in_battle --> <!-- observed 2, expected 1 --> |
| Player uses Volt Switch. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_eject_button_is_consumed_after_volt_switch --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Player uses Volt Switch. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_eject_button_replaces_the_target_after_volt_switch --> <!-- observed 1, expected 2 --> |
| Player uses Volt Switch. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_eject_button_keeps_the_volt_switch_user_in_battle --> <!-- observed 2, expected 1 --> |
| Opponent uses U-turn. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_eject_button_is_consumed_after_u_turn --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Opponent uses U-turn. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_eject_button_replaces_the_target_after_u_turn --> <!-- observed 1, expected 2 --> |
| Opponent uses U-turn. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_eject_button_keeps_the_u_turn_user_in_battle --> <!-- observed 2, expected 1 --> |
| Opponent uses Volt Switch. Check the item. | Snorlax uses the Eject Button. | Snorlax keeps the Eject Button. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_eject_button_is_consumed_after_volt_switch --> <!-- observed EJECT_BUTTON, expected NO_ITEM --> |
| Opponent uses Volt Switch. Check the holder. | Slot 2 replaces Snorlax. | Snorlax stays in battle. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_eject_button_replaces_the_target_after_volt_switch --> <!-- observed 1, expected 2 --> |
| Opponent uses Volt Switch. Check the attacker. | Octillery stays in battle. | Slot 2 replaces Octillery. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_eject_button_keeps_the_volt_switch_user_in_battle --> <!-- observed 2, expected 1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery uses Tackle. | Slot 2 replaces Snorlax. |
| U-turn or Volt Switch misses. | Both members stay in battle. Snorlax keeps the item. |
| Snorlax has no item. | Slot 2 replaces Octillery. Snorlax stays in battle. |

The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5635-L5649) keeps the first request.
A separate build gave the item priority.
All 60 tests for the order of switch effects passed in that build.

## Red Card after a switch move

The [tests](../tests/battles/switches/precedence.rs) give Octillery one reserve.
Octillery leaves the battle under both rules.
The [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) must force that switch.
The tests check the item and the message separately.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses U-turn. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_red_card_is_consumed_after_u_turn --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Player uses U-turn. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_red_card_announces_the_forced_switch_after_u_turn --> <!-- observed false, expected true --> |
| Player uses Volt Switch. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_red_card_is_consumed_after_volt_switch --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Player uses Volt Switch. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_red_card_announces_the_forced_switch_after_volt_switch --> <!-- observed false, expected true --> |
| Opponent uses U-turn. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_red_card_is_consumed_after_u_turn --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Opponent uses U-turn. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_red_card_announces_the_forced_switch_after_u_turn --> <!-- observed false, expected true --> |
| Opponent uses Volt Switch. Check the item. | Snorlax uses the Red Card. | Snorlax keeps the Red Card. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_red_card_is_consumed_after_volt_switch --> <!-- observed RED_CARD, expected NO_ITEM --> |
| Opponent uses Volt Switch. Check the message. | The message contains “was dragged out!” | There is no message for a forced switch. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_red_card_announces_the_forced_switch_after_volt_switch --> <!-- observed false, expected true --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery uses Tackle. | The game announces the forced switch. |
| U-turn or Volt Switch misses. | Snorlax keeps the Red Card. |
| Snorlax has no item. | Octillery switches without a forced switch message. |

The [switch routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5635-L5649) keeps the move request.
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
| Player attacks with Suction Cups. | Slot 2 replaces Snorlax. | Snorlax stays in slot 1. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_the_attackers_suction_cups_cannot_block_eject_button --> <!-- observed 1, expected 2 --> |
| Opponent attacks with Suction Cups. | Slot 2 replaces Snorlax. | Snorlax stays in slot 1. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_the_attackers_suction_cups_cannot_block_eject_button --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Octillery has Sniper. | Slot 2 replaces Snorlax. |
| Octillery has Suction Cups. Snorlax has a Red Card. | Snorlax uses the card. Octillery stays in battle. |

The [ability check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L863-L886) applies to both switch items.
The separate build omitted this check when the target switched.
Snorlax then left the battle.

## Red Card before recoil and recovery

Octillery starts with 75 HP in the [tests](../tests/battles/switches/precedence.rs).
Octillery uses Tackle on Snorlax.
The [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect) must remove Octillery before its item changes its HP.
The tests read the HP of Octillery on the bench.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player holds a Life Orb. | Octillery keeps 75 HP. | Octillery has 60 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_red_card_prevents_life_orb_damage --> <!-- observed 60, expected 75 --> |
| Player holds a Shell Bell. | Octillery keeps 75 HP. | Octillery has 78 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::player_red_card_prevents_shell_bell_recovery --> <!-- observed 78, expected 75 --> |
| Opponent holds a Life Orb. | Octillery keeps 75 HP. | Octillery has 60 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_red_card_prevents_life_orb_damage --> <!-- observed 60, expected 75 --> |
| Opponent holds a Shell Bell. | Octillery keeps 75 HP. | Octillery has 78 HP. | [8d20fd09][game-8d20fd09] <!-- test switches::precedence::opponent_red_card_prevents_shell_bell_recovery --> <!-- observed 78, expected 75 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Use a Life Orb without a Red Card. | Octillery has 60 HP. |
| Use a Shell Bell without a Red Card. | Octillery has 78 HP. |

The [game checks the attacker first](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3721-L3724).
A separate build checked the Red Card first and omitted the attacker item for this switch.
Octillery kept 75 HP in all four cases.

## Eject Pack after an Attack boost

In the [tests](../tests/battles/switches/pack.rs), Mew holds an Eject Pack.
Snorlax uses Growl after Mew increases its Attack.
The [Eject Pack](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L1712-L1727) must respond to the decrease.
The tests check the active party slot.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player uses Growth. Attack falls from +1 to 0. | Slot 2 replaces Mew. | Mew stays in slot 1. | [8d20fd09][game-8d20fd09] <!-- test switches::pack::player_eject_pack_activates_from_plus_one_to_zero --> <!-- observed 1, expected 2 --> |
| Player uses Swords Dance. Attack falls from +2 to +1. | Slot 2 replaces Mew. | Mew stays in slot 1. | [8d20fd09][game-8d20fd09] <!-- test switches::pack::player_eject_pack_activates_from_plus_two_to_plus_one --> <!-- observed 1, expected 2 --> |
| Opponent uses Growth. Attack falls from +1 to 0. | Slot 2 replaces Mew. | Mew stays in slot 1. | [8d20fd09][game-8d20fd09] <!-- test switches::pack::opponent_eject_pack_activates_from_plus_one_to_zero --> <!-- observed 1, expected 2 --> |
| Opponent uses Swords Dance. Attack falls from +2 to +1. | Slot 2 replaces Mew. | Mew stays in slot 1. | [8d20fd09][game-8d20fd09] <!-- test switches::pack::opponent_eject_pack_activates_from_plus_two_to_plus_one --> <!-- observed 1, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Growl reduces Attack from 0 to −1. | Slot 2 replaces Mew. The pack is gone. |
| Contrary reverses the decrease. | The holder stays in battle and keeps the pack. |
| Use White Herb with Growth or Swords Dance. | Mew keeps the herb. The final stage is 0 or +1. |
| Use White Herb without an Attack boost. | The herb restores Attack to 0. Mew stays in battle. |

The [item routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3568-L3600) tests for a stage below 0.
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
| Growl. | Attack falls to −1. | Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_growl --> <!-- observed 0, expected -1 --> |
| Leer. | Defense falls to −1. | Defense stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_leer --> <!-- observed 0, expected -1 --> |
| Screech. | Defense falls to −2. | Defense stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_screech --> <!-- observed 0, expected -2 --> |
| Charm. | Attack falls to −2. | Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_charm --> <!-- observed 0, expected -2 --> |
| String Shot. | Speed falls to −2. | Speed stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_string_shot --> <!-- observed 0, expected -2 --> |
| Flash. | Accuracy falls to −1. | Accuracy stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_flash --> <!-- observed 0, expected -1 --> |
| Mud-Slap. | Accuracy falls to −1. | Accuracy stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_mud_slap --> <!-- observed 0, expected -1 --> |
| Bulldoze. | Speed falls to −1. | Speed stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_bulldoze --> <!-- observed 0, expected -1 --> |
| Shadow Ball. | Special Defense falls to −1. | Special Defense stays at 0. | [8d20fd09][game-8d20fd09] <!-- test screens::mist::infiltrator_bypasses_mist_with_shadow_ball --> <!-- observed 0, expected -1 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Crobat has Inner Focus. Mew has Mist. | Each move leaves the stat at 0. |
| Crobat has Inner Focus. Mew has no Mist. | All nine moves lower the specified stat. |
| Mew uses Close Combat with Mist. | Defense falls to −1. |
| Use Safeguard and Guard Spec. in separate turns. | Each counter decreases separately. |

The [stat routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/stats.asm#L81-L96) checks Mist without a check for Infiltrator.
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
| Player in rain, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::player_solar_beam_in_rain --> <!-- observed 54, expected 28 --> |
| Player in rain, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_rain --> <!-- observed 54, expected 28 --> |
| Player in a sandstorm, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::player_solar_beam_in_sand --> <!-- observed 54, expected 28 --> |
| Player in a sandstorm, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_sand --> <!-- observed 54, expected 28 --> |
| Player in hail, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::player_solar_beam_in_hail --> <!-- observed 54, expected 28 --> |
| Player in hail, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::player_solar_beam_with_herb_in_hail --> <!-- observed 54, expected 28 --> |
| Opponent in rain, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::opponent_solar_beam_in_rain --> <!-- observed 54, expected 28 --> |
| Opponent in rain, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_rain --> <!-- observed 54, expected 28 --> |
| Opponent in a sandstorm, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::opponent_solar_beam_in_sand --> <!-- observed 54, expected 28 --> |
| Opponent in a sandstorm, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_sand --> <!-- observed 54, expected 28 --> |
| Opponent in hail, without an item. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::opponent_solar_beam_in_hail --> <!-- observed 54, expected 28 --> |
| Opponent in hail, with a Power Herb. | Mew loses 28 HP. | Mew loses 54 HP. | [8d20fd09][game-8d20fd09] <!-- test weather::solar_beam::opponent_solar_beam_with_herb_in_hail --> <!-- observed 54, expected 28 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clear weather without an item. | Raichu charges for one turn. Mew loses 54 HP on the next turn. |
| Clear weather with a Power Herb. | Raichu uses the item. Mew loses 54 HP on the first turn of the move. |
| Sun with or without a Power Herb. | Raichu attacks immediately. Mew loses 54 HP. Raichu keeps the item if present. |
| Rain, sand, or hail. | Raichu charges without the item. A Power Herb permits an immediate attack and disappears. |

The [charge check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L573-L601) changes the turn of the attack.
The [power calculation](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3919-L3937) uses the full power.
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
| Player target. Golduck takes a hit from Ice Beam. | Golduck stays healthy. | Golduck freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::player_sun_prevents_freeze_from_ice_beam --> <!-- observed Freeze, expected Healthy --> |
| Player target. Golduck takes a hit from Ice Punch. | Golduck stays healthy. | Golduck freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::player_sun_prevents_freeze_from_ice_punch --> <!-- observed Freeze, expected Healthy --> |
| Player target. Golduck takes a hit from Blizzard. | Golduck stays healthy. | Golduck freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::player_sun_prevents_freeze_from_blizzard --> <!-- observed Freeze, expected Healthy --> |
| Player target. Ice Beam hits Dewgong, an Ice type. | Dewgong stays healthy. | Dewgong freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::player_ice_type_resists_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Player target. Ice Beam hits Mew with Safeguard. | Mew stays healthy. | Mew freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::player_safeguard_prevents_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Player target. Ice Beam hits Eevee with a burn. | Eevee keeps the burn. | Eevee freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::player_ice_beam_keeps_the_burn_in_sun --> <!-- observed Freeze, expected Burn --> |
| Player target. Ice Beam hits Eevee with poison. | Eevee keeps the poison. | Eevee freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::player_ice_beam_keeps_poison_in_sun --> <!-- observed Freeze, expected Poison --> |
| Opponent target. Golduck takes a hit from Ice Beam. | Golduck stays healthy. | Golduck freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::opponent_sun_prevents_freeze_from_ice_beam --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Golduck takes a hit from Ice Punch. | Golduck stays healthy. | Golduck freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::opponent_sun_prevents_freeze_from_ice_punch --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Golduck takes a hit from Blizzard. | Golduck stays healthy. | Golduck freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::opponent_sun_prevents_freeze_from_blizzard --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Ice Beam hits Dewgong, an Ice type. | Dewgong stays healthy. | Dewgong freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::opponent_ice_type_resists_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Ice Beam hits Mew with Safeguard. | Mew stays healthy. | Mew freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::opponent_safeguard_prevents_freeze_in_sun --> <!-- observed Freeze, expected Healthy --> |
| Opponent target. Ice Beam hits Eevee with a burn. | Eevee keeps the burn. | Eevee freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::opponent_ice_beam_keeps_the_burn_in_sun --> <!-- observed Freeze, expected Burn --> |
| Opponent target. Ice Beam hits Eevee with poison. | Eevee keeps the poison. | Eevee freezes. | [8d20fd09][game-8d20fd09] <!-- test weather::freeze::opponent_ice_beam_keeps_poison_in_sun --> <!-- observed Freeze, expected Poison --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clear weather. Golduck has Damp. | All three attacks can freeze Golduck on a roll of 0. |
| Sunlight. Golduck has Cloud Nine. | All three attacks can freeze Golduck on a roll of 0. |
| Sunlight. Golduck has Damp. | All three attacks leave Golduck healthy on a roll of 10. |
| Clear weather. Ice Beam hits Dewgong or Mew with Safeguard. | Both targets stay healthy. |
| Clear weather. Ice Beam hits Eevee with a burn or poison. | Eevee keeps its status. |
| Eevee is frozen before Sunny Day. | A roll of 0 thaws Eevee. A roll of 1 leaves Eevee frozen. |

The [sunlight check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4954-L4964) returns with the zero flag set.
The [caller](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5229-L5235) accepts that result as permission to freeze the target.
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
The test records the [random byte](tests.md) that the game uses.
A missing byte is an error even if the final HP is correct.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Sturdy at full HP. | Geodude survives with 1 HP. | Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::player_sturdy_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Player. Focus Sash at full HP. | Geodude uses the item and survives with 1 HP. | Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::player_focus_sash_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Player. Focus Band at 20 HP. Byte 29. | The game uses 29. Geodude survives with 1 HP. | The game skips the check. Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::player_focus_band_stops_confusion_on_29 --> <!-- observed [], expected [29] --> |
| Player. Focus Band at 20 HP. Byte 30. | The game uses 30. Geodude faints. | The game skips the check. Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::player_focus_band_checks_confusion_and_fails_on_30 --> <!-- observed [], expected [30] --> |
| Opponent. Sturdy at full HP. | Geodude survives with 1 HP. | Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::opponent_sturdy_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Opponent. Focus Sash at full HP. | Geodude uses the item and survives with 1 HP. | Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::opponent_focus_sash_keeps_one_hp_after_confusion --> <!-- observed 0, expected 1 --> |
| Opponent. Focus Band at 20 HP. Byte 29. | The game uses 29. Geodude survives with 1 HP. | The game skips the check. Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::opponent_focus_band_stops_confusion_on_29 --> <!-- observed [], expected [29] --> |
| Opponent. Focus Band at 20 HP. Byte 30. | The game uses 30. Geodude faints. | The game skips the check. Geodude faints. | [8d20fd09][game-8d20fd09] <!-- test status::survival::opponent_focus_band_checks_confusion_and_fails_on_30 --> <!-- observed [], expected [30] --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Full HP with Rock Head and no item. | Geodude faints. |
| 20 HP with Sturdy or Focus Sash. | Geodude faints. |
| Full HP with Focus Sash. Geodude uses Splash. | Geodude keeps 115 HP and the item. |
| 20 HP with Focus Band. Dragon Rage hits. | The game uses the specified byte. Geodude survives on 29 and faints on 30. |

The [confusion routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L733-L752) sends the damage to a [separate routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4710-L4725).
A comparison build used the [survival checks](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2703-L2747) for the three protections.
All 20 survival tests and all 12 random number tests passed in that build.

## Recharge after a late hit

In these [tests](../tests/battles/status/late_flinch.rs), Mew moves first and hits Koffing.
Koffing uses Tackle with King’s Rock, Razor Fang, or Stench.
The test supplies 9 for the flinch check.
On the next turn, the test selects Swords Dance if the menu permits the move.

A [flinch](https://bulbapedia.bulbagarden.net/wiki/Flinch) cannot prevent an action that is complete.
The [recharge rule](https://bulbapedia.bulbagarden.net/wiki/Hyper_Beam_(move)#Generation_II) requires Mew to wait one turn after the hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Hyper Beam. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::player_hyper_beam_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Hyper Beam. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::player_hyper_beam_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Hyper Beam. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::player_hyper_beam_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Giga Impact. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::player_giga_impact_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Giga Impact. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::player_giga_impact_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Player. Giga Impact. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::player_giga_impact_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Hyper Beam. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::opponent_hyper_beam_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Hyper Beam. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::opponent_hyper_beam_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Hyper Beam. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::opponent_hyper_beam_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Giga Impact. King’s Rock. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::opponent_giga_impact_still_needs_recharge_after_kings_rock_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Giga Impact. Razor Fang. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::opponent_giga_impact_still_needs_recharge_after_razor_fang_on_9 --> <!-- observed 2, expected 0 --> |
| Opponent. Giga Impact. Stench. | Mew recharges. Attack stays at 0. | Mew uses Swords Dance. Attack increases to +2. | [8d20fd09][game-8d20fd09] <!-- test status::late_flinch::opponent_giga_impact_still_needs_recharge_after_stench_on_9 --> <!-- observed 2, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Tackle with King’s Rock or Razor Fang. Value 10. | Mew recharges after either move. |
| Tackle with Stench. Value 10. | Mew recharges after either move. |
| Headbutt. Values 29 and 30. | Mew recharges after either move. |

The [move check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5713-L5735) verifies which member moved first.
The [item and ability check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3432-L3458) skips this step.
Both paths can [clear the recharge flag](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L6087-L6092).
A comparison build checked the turn order on both paths.
All 32 tests passed in that build.

## Flinches with Covert Cloak

In the [flinch tests](../tests/battles/status/flinch.rs), Eevee holds [Covert Cloak](https://bulbapedia.bulbagarden.net/wiki/Covert_Cloak#Effect).
Koffing or Sylveon uses Tackle before Eevee can use Swords Dance.
[Serene Grace](https://bulbapedia.bulbagarden.net/wiki/Flinch#Generation_V_onwards) doubles the chance of a flinch from King’s Rock or Razor Fang.
The cloak must prevent the flinch in both cases.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. King’s Rock. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_kings_rock_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Player. Razor Fang. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_razor_fang_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Player. Stench. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_stench_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Player. Serene Grace with King’s Rock. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_serene_grace_with_kings_rock_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |
| Player. Serene Grace with Razor Fang. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_serene_grace_with_razor_fang_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |
| Opponent. King’s Rock. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_kings_rock_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Opponent. Razor Fang. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_razor_fang_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Opponent. Stench. Value 9. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_stench_fails_against_covert_cloak_on_9 --> <!-- observed true, expected false --> |
| Opponent. Serene Grace with King’s Rock. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_serene_grace_with_kings_rock_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |
| Opponent. Serene Grace with Razor Fang. Value 19. | Eevee uses Swords Dance. | Eevee flinches and loses its action. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_serene_grace_with_razor_fang_fails_against_covert_cloak_on_19 --> <!-- observed true, expected false --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Headbutt against Covert Cloak. Value 29. | Eevee can use Swords Dance. |
| No cloak. King’s Rock, Razor Fang, or Stench. | Eevee flinches on 9 and acts on 10. |
| No cloak. Serene Grace with either item. | Eevee flinches on 19 and acts on 20. |
| Caterpie with Shield Dust. King’s Rock, Razor Fang, or Stench. | Caterpie can use Swords Dance. |

The [move check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2394-L2412) tests for Shield Dust and Covert Cloak.
The [extra flinch check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3432-L3458) tests only for Shield Dust.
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
| Player. King’s Rock. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_kings_rock_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Player. Razor Fang. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_razor_fang_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Player. Stench. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::player_stench_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Opponent. King’s Rock. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_kings_rock_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Opponent. Razor Fang. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_razor_fang_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |
| Opponent. Stench. | Eevee uses Swords Dance. Attack increases to +2. | Eevee flinches. Attack stays at 0. | [8d20fd09][game-8d20fd09] <!-- test status::flinch::opponent_stench_cannot_flinch_through_a_broken_substitute --> <!-- observed 0, expected 2 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| The substitute absorbs Tackle and stays in place. | Eevee uses Swords Dance. |
| Headbutt breaks the substitute. | Eevee uses Swords Dance. |

The [hit routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3256-L3265) checks for a substitute after damage.
A comparison build also checked [what the attack hit](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L1327-L1334) before the [extra flinch check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L3432-L3458).
All 16 substitute tests passed in that build.

## Protection against Poison Touch

In the [Poison Touch tests](../tests/battles/status/poison_touch.rs), Grimer hits Caterpie with Tackle.
The test supplies 2 for the chance of poison.
[Shield Dust](https://bulbapedia.bulbagarden.net/wiki/Shield_Dust_(Ability)#Effect) and [Covert Cloak](https://bulbapedia.bulbagarden.net/wiki/Covert_Cloak#Effect) must each prevent the effect of [Poison Touch](https://bulbapedia.bulbagarden.net/wiki/Poison_Touch_(Ability)#Effect).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Shield Dust. | Caterpie stays healthy. | Tackle poisons Caterpie. | [8d20fd09][game-8d20fd09] <!-- test status::poison_touch::player_shield_dust_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |
| Player. Covert Cloak. | Caterpie stays healthy. | Tackle poisons Caterpie. | [8d20fd09][game-8d20fd09] <!-- test status::poison_touch::player_covert_cloak_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |
| Opponent. Shield Dust. | Caterpie stays healthy. | Tackle poisons Caterpie. | [8d20fd09][game-8d20fd09] <!-- test status::poison_touch::opponent_shield_dust_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |
| Opponent. Covert Cloak. | Caterpie stays healthy. | Tackle poisons Caterpie. | [8d20fd09][game-8d20fd09] <!-- test status::poison_touch::opponent_covert_cloak_blocks_poison_touch --> <!-- observed Poison, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Run Away and no item. | Tackle poisons Caterpie on 2. Caterpie stays healthy on 3. |
| Water Gun with Poison Touch. | The target stays healthy. |
| Tackle with Sticky Hold. | The target stays healthy. |

[Poison Touch](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L842-L855) continues into the Poison Point routine.
This sets the flag that skips [both checks](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L861-L879).
A comparison build set the flag for an ability of the attacker.
All 14 Poison Touch tests passed in that build.

## Synchronize with a held orb

In the [orb tests](../tests/battles/status/synchronize.rs), Abra holds the orb.
Both members use Splash.
The orb gives Abra a status at the end of the turn.
A status from the user’s held item cannot activate [Synchronize](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Effect).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Flame Orb. | Machop stays healthy. | Synchronize burns Machop. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::player_synchronize_keeps_flame_orb_on_one_side --> <!-- observed Burn, expected Healthy --> |
| Player. Toxic Orb. | Machop stays healthy. | Synchronize badly poisons Machop. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::player_synchronize_keeps_toxic_orb_on_one_side --> <!-- observed Toxic, expected Healthy --> |
| Opponent. Flame Orb. | Machop stays healthy. | Synchronize burns Machop. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::opponent_synchronize_keeps_flame_orb_on_one_side --> <!-- observed Burn, expected Healthy --> |
| Opponent. Toxic Orb. | Machop stays healthy. | Synchronize badly poisons Machop. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::opponent_synchronize_keeps_toxic_orb_on_one_side --> <!-- observed Toxic, expected Healthy --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Magic Guard and a Flame Orb. | Only Abra has a burn. |
| Abra has Magic Guard and a Toxic Orb. | Only Abra has bad poison. |
| Machop uses Ember on Abra with Synchronize. The attack burns Abra. | Synchronize burns Machop. |

The [orb routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L1024-L1055) uses the [attack routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5235-L5252).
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
| Player. Will-O-Wisp. | Machop gets a burn. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::player_synchronize_returns_burn_through_a_substitute --> <!-- observed Healthy, expected Burn --> |
| Player. PoisonPowder. | Machop gets poison. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::player_synchronize_returns_poison_through_a_substitute --> <!-- observed Healthy, expected Poison --> |
| Player. Toxic. | Machop gets bad poison. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::player_synchronize_returns_bad_poison_through_a_substitute --> <!-- observed Healthy, expected Toxic --> |
| Player. Glare. | Machop gets paralysis. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::player_synchronize_returns_paralysis_through_a_substitute --> <!-- observed Healthy, expected Paralysis --> |
| Opponent. Will-O-Wisp. | Machop gets a burn. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::opponent_synchronize_returns_burn_through_a_substitute --> <!-- observed Healthy, expected Burn --> |
| Opponent. PoisonPowder. | Machop gets poison. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::opponent_synchronize_returns_poison_through_a_substitute --> <!-- observed Healthy, expected Poison --> |
| Opponent. Toxic. | Machop gets bad poison. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::opponent_synchronize_returns_bad_poison_through_a_substitute --> <!-- observed Healthy, expected Toxic --> |
| Opponent. Glare. | Machop gets paralysis. | Machop stays healthy. | [8d20fd09][game-8d20fd09] <!-- test status::synchronize::opponent_synchronize_returns_paralysis_through_a_substitute --> <!-- observed Healthy, expected Paralysis --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Magic Guard. Machop has a substitute. | Only Abra gets the status. |
| Abra has Synchronize and a Lum Berry. Machop has no substitute. | Machop gets the status. The berry cures Abra. |

[Synchronize](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L521-L550) uses the [move check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5435-L5445).
The [status check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4963-L4971) uses a flag to test for a substitute.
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
| Player. Absorb. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_absorb --> <!-- observed 54, expected 60 --> |
| Player. Mega Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_mega_drain --> <!-- observed 54, expected 60 --> |
| Player. Giga Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_giga_drain --> <!-- observed 54, expected 60 --> |
| Player. Drain Punch. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_drain_punch --> <!-- observed 54, expected 60 --> |
| Player. Leech Life. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_leech_life --> <!-- observed 54, expected 60 --> |
| Player. Draining Kiss. | Abra keeps 60 HP. | Abra has 51 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_draining_kiss --> <!-- observed 51, expected 60 --> |
| Player. Dream Eater. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::player_magic_guard_prevents_ooze_damage_from_dream_eater --> <!-- observed 54, expected 60 --> |
| Opponent. Absorb. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_absorb --> <!-- observed 54, expected 60 --> |
| Opponent. Mega Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_mega_drain --> <!-- observed 54, expected 60 --> |
| Opponent. Giga Drain. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_giga_drain --> <!-- observed 54, expected 60 --> |
| Opponent. Drain Punch. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_drain_punch --> <!-- observed 54, expected 60 --> |
| Opponent. Leech Life. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_leech_life --> <!-- observed 54, expected 60 --> |
| Opponent. Draining Kiss. | Abra keeps 60 HP. | Abra has 51 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_draining_kiss --> <!-- observed 51, expected 60 --> |
| Opponent. Dream Eater. | Abra keeps 60 HP. | Abra has 54 HP. | [8d20fd09][game-8d20fd09] <!-- test health::liquid_ooze::opponent_magic_guard_prevents_ooze_damage_from_dream_eater --> <!-- observed 54, expected 60 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Abra has Synchronize. Tentacool has Liquid Ooze. | Abra has 51 HP after Draining Kiss and 54 HP after the other moves. |
| Abra has Magic Guard. Tentacool has Clear Body. | Abra has 69 HP after Draining Kiss and 66 HP after the other moves. |

The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5144-L5164) checks Liquid Ooze before it subtracts HP.
A comparison build also checked Magic Guard before this subtraction.
All 42 tests passed in that build.

## Crash damage with Magic Guard

In the [tests](../tests/battles/health/crash.rs), Clefairy uses Hi Jump Kick at 145 HP.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) prevents crash damage.
[Rock Head](https://bulbapedia.bulbagarden.net/wiki/Rock_Head_(Ability)#Effect) permits crash damage.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. The accuracy check fails on 90. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [8d20fd09][game-8d20fd09] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_a_miss --> <!-- observed 72, expected 0 --> |
| Player. Mew uses Protect. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [8d20fd09][game-8d20fd09] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_protect --> <!-- observed 72, expected 0 --> |
| Player. Gastly is immune. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [8d20fd09][game-8d20fd09] <!-- test health::crash::player_magic_guard_keeps_all_hp_after_a_ghost --> <!-- observed 72, expected 0 --> |
| Opponent. The accuracy check fails on 90. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [8d20fd09][game-8d20fd09] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_a_miss --> <!-- observed 72, expected 0 --> |
| Opponent. Mew uses Protect. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [8d20fd09][game-8d20fd09] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_protect --> <!-- observed 72, expected 0 --> |
| Opponent. Gastly is immune. | Clefairy loses 0 HP. | Clefairy loses 72 HP. | [8d20fd09][game-8d20fd09] <!-- test health::crash::opponent_magic_guard_keeps_all_hp_after_a_ghost --> <!-- observed 72, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. Hi Jump Kick fails. | Clefairy loses 72 HP. |
| Clefairy has Magic Guard. Hi Jump Kick hits. | Clefairy keeps 145 HP. |
| Aerodactyl has Rock Head. Hi Jump Kick fails. | Aerodactyl loses half of its maximum HP. |

The [crash routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L2816-L2831) subtracts HP after the miss message.
A comparison build checked Magic Guard first.
All 48 tests passed in that build.

## Reckless with Flare Blitz

In the [tests](../tests/battles/health/reckless.rs), Hitmonlee has 140 Attack.
Mew has 120 Defense.
The game uses the maximum regular damage value.
[Reckless](https://bulbapedia.bulbagarden.net/wiki/Reckless_(Ability)#Effect) increases the power of a recoil move by 20%.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Flare Blitz with Reckless. | Mew loses 75 HP. | Mew loses 63 HP. | [8d20fd09][game-8d20fd09] <!-- test health::reckless::player_reckless_boosts_flare_blitz --> <!-- observed 63, expected 75 --> |
| Opponent. Flare Blitz with Reckless. | Mew loses 75 HP. | Mew loses 63 HP. | [8d20fd09][game-8d20fd09] <!-- test health::reckless::opponent_reckless_boosts_flare_blitz --> <!-- observed 63, expected 75 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Flare Blitz with Limber. | Mew loses 63 HP. |
| Double-Edge or Brave Bird with Reckless. | Mew loses 75 HP. |
| Double-Edge or Brave Bird with Limber. | Mew loses 63 HP. |
| Tackle or Struggle with either ability. | Tackle removes 22 HP. Struggle removes 27 HP. |

The [ability routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L1892-L1907) checks two move effects.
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
| Player. Attack at −6. | The move succeeds. Shuckle keeps 48 HP. | The move fails. Shuckle keeps 95 HP. | [8d20fd09][game-8d20fd09] <!-- test health::belly_drum::player_contrary_from_minus_6 --> <!-- observed 95, expected 48 --> |
| Player. Attack at +6. | The move fails. Shuckle keeps 95 HP. | The move succeeds. Shuckle keeps 48 HP. | [8d20fd09][game-8d20fd09] <!-- test health::belly_drum::player_contrary_from_plus_6 --> <!-- observed 48, expected 95 --> |
| Opponent. Attack at −6. | The move succeeds. Shuckle keeps 48 HP. | The move fails. Shuckle keeps 95 HP. | [8d20fd09][game-8d20fd09] <!-- test health::belly_drum::opponent_contrary_from_minus_6 --> <!-- observed 95, expected 48 --> |
| Opponent. Attack at +6. | The move fails. Shuckle keeps 95 HP. | The move succeeds. Shuckle keeps 48 HP. | [8d20fd09][game-8d20fd09] <!-- test health::belly_drum::opponent_contrary_from_plus_6 --> <!-- observed 48, expected 95 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Shuckle has Contrary. Attack starts at −5, −1, 0, +1, or +5. | Attack decreases to −6. Shuckle keeps 48 HP. |
| Shuckle has Gluttony. Attack starts at +6. | The move fails. Shuckle keeps 95 HP. |
| Shuckle has Gluttony. Attack starts at −6. | Attack increases to +6. Shuckle keeps 48 HP. |

The [move](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/belly_drum.asm#L1-L12) checks the result of the [reversed stat change](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/stats.asm#L49-L57).
A comparison build checked the initial Attack stage before the change.
All 50 tests passed in that build.

## Damp on the user of Explosion

The [tests](../tests/battles/health/explosion.rs) put [Damp](https://pokemondb.net/ability/damp) on the user, the target, or both.
Damp must prevent Explosion on either side of the field.
[Mew](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/pokemon/base_stats/mew.asm) can learn Skill Swap and Explosion.
Mew uses Skill Swap on [Golduck](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/pokemon/base_stats/golduck.asm) on turn 1 and Explosion on turn 2.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Golduck starts with Damp. | Golduck keeps 68 HP. The target keeps all HP. | Golduck faints. The target loses HP. | [8d20fd09][game-8d20fd09] <!-- test health::explosion::player_damp_blocks_the_holders_own_explosion --> <!-- observed 0, expected 68 --> |
| Player. Mew gets Damp from Skill Swap. | Mew keeps 76 HP. The target keeps all HP. | Mew faints. The target loses HP. | [8d20fd09][game-8d20fd09] <!-- test health::explosion::player_damp_from_skill_swap_blocks_explosion --> <!-- observed 0, expected 76 --> |
| Opponent. Golduck starts with Damp. | Golduck keeps 68 HP. The target keeps all HP. | Golduck faints. The target loses HP. | [8d20fd09][game-8d20fd09] <!-- test health::explosion::opponent_damp_blocks_the_holders_own_explosion --> <!-- observed 0, expected 68 --> |
| Opponent. Mew gets Damp from Skill Swap. | Mew keeps 76 HP. The target keeps all HP. | Mew faints. The target loses HP. | [8d20fd09][game-8d20fd09] <!-- test health::explosion::opponent_damp_from_skill_swap_blocks_explosion --> <!-- observed 0, expected 76 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Only the target has Damp. The user has Swift Swim. | Both Pokémon keep all HP. |
| Both Pokémon have Damp. | Both Pokémon keep all HP. |
| Mew gets Swift Swim from Skill Swap. | Mew faints. The target loses HP. |
| The user has Mold Breaker or Neutralizing Gas. The target has Damp. | The user faints. The target loses HP. |

The [ability check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L917-L925) and the [Explosion routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/explosion.asm#L1-L4) read the ability of the target.
A comparison build also checked the ability of the user before HP loss.
All 46 tests for Explosion passed in that build.

## Magic Guard against Aftermath

In the [tests](../tests/battles/health/aftermath.rs), Clefairy has 145 HP.
Tackle removes the last HP of Electrode.
[Aftermath](https://bulbapedia.bulbagarden.net/wiki/Aftermath_(Ability)#Effect) causes indirect damage.
[Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) must prevent this damage.
The [game description](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/abilities/descriptions.asm#L585-L588) limits damage to attacks.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Clefairy has Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 36 HP. | [8d20fd09][game-8d20fd09] <!-- test health::aftermath::player_magic_guard_prevents_aftermath_damage --> <!-- observed 36, expected 0 --> |
| Opponent. Clefairy has Magic Guard. | Clefairy loses 0 HP. | Clefairy loses 36 HP. | [8d20fd09][game-8d20fd09] <!-- test health::aftermath::opponent_magic_guard_prevents_aftermath_damage --> <!-- observed 36, expected 0 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Clefairy has Cute Charm. | Clefairy loses 36 HP. |
| Golduck has Damp or holds Protective Pads. | Golduck loses 0 HP. |
| Golduck uses Water Gun. | Golduck loses 0 HP. |
| Electrode survives the contact move. | The attacker loses 0 HP. |

The [Aftermath routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L625-L641) checks Damp and contact.
A comparison build also checked Magic Guard before damage.
All 26 tests passed in that build.

## Ghost Curse against a substitute

The [tests](../tests/battles/health/curse.rs) use the [Generation V rule](https://bulbapedia.bulbagarden.net/wiki/Curse_(move)#Generation_V) for a Ghost type.
Mew uses Substitute before Gastly uses Curse.
Mew has 132 HP after Substitute. Gastly has 105 HP.
The [game features](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#L50-L58) specify the type of Curse.
They do not specify the effect on a substitute.
The reference game uses the earlier rule. Confirm the intended rule before a game change.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Player. Gastly uses Curse. | Gastly has 53 HP. Mew has 89 HP. | Gastly keeps 105 HP. Mew keeps 132 HP. The move fails. | [8d20fd09][game-8d20fd09] <!-- test health::curse::player_a_substitute_does_not_block_a_ghost_curse --> <!-- observed (105, 132), expected (53, 89) --> |
| Opponent. Gastly uses Curse. | Gastly has 53 HP. Mew has 89 HP. | Gastly keeps 105 HP. Mew keeps 132 HP. The move fails. | [8d20fd09][game-8d20fd09] <!-- test health::curse::opponent_a_substitute_does_not_block_a_ghost_curse --> <!-- observed (105, 132), expected (53, 89) --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew uses Protect or Splash. | Gastly has 53 HP. Mew has 132 HP. |
| Mew uses Dig or Fly. | Gastly keeps 105 HP. Mew keeps 175 HP. |
| Gastly uses Curse again on the same target. | Gastly pays no more HP. Mew loses another 43 HP. |

A comparison build removed the [substitute check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/curse.asm#L14-L21) for the Ghost effect.
All 54 tests passed in that build.

## Leech Seed

**The rule for Polished Crystal needs confirmation.**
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
| Recovery for Venusaur at 30 HP | Gain 29 HP. End with 59 HP. | Gain 14 HP. End with 44 HP. | [8d20fd09][game-8d20fd09] <!-- test moves::leech_seed::seed_heals_by_the_amount_lost --> <!-- observed 14, expected 29 --> |
| Recovery for Eevee at 20 HP after a switch | Gain 29 HP. End with 49 HP. | Gain 14 HP. End with 34 HP. | [8d20fd09][game-8d20fd09] <!-- test moves::leech_seed::seed_heals_the_replacement_by_the_full_amount --> <!-- observed 34, expected 49 --> |
| Player. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_a_healthy_target_supplies_fourteen_hp --> <!-- observed 47, expected 54 --> |
| Player. Big Root. Tentacool loses 14 HP. | Abra ends with 58 HP. | Abra ends with 49 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_big_root_increases_recovery_to_eighteen --> <!-- observed 49, expected 58 --> |
| Player. Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 26 HP. | Abra ends with 33 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_liquid_ooze_removes_fourteen_hp --> <!-- observed 33, expected 26 --> |
| Player. Big Root and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 22 HP. | Abra ends with 31 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_big_root_increases_ooze_damage_to_eighteen --> <!-- observed 31, expected 22 --> |
| Player. Magic Guard and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 40 HP. | Abra ends with 33 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_magic_guard_stops_liquid_ooze --> <!-- observed 33, expected 40 --> |
| Player. Magic Guard. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_magic_guard_allows_seed_recovery --> <!-- observed 47, expected 54 --> |
| Player. Tentacool has 8 HP. | Abra ends with 48 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_recovery_uses_the_last_eight_hp --> <!-- observed 47, expected 48 --> |
| Player. Tentacool has 1 HP. | Abra ends with 41 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_recovery_uses_the_last_hp --> <!-- observed 47, expected 41 --> |
| Player. Liquid Ooze. Tentacool has 1 HP. | Abra ends with 39 HP. | Abra ends with 33 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_ooze_uses_the_last_hp --> <!-- observed 33, expected 39 --> |
| Player. Big Root. Tentacool has 8 HP. | Abra ends with 50 HP. | Abra ends with 49 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_big_root_applies_to_the_last_eight_hp --> <!-- observed 49, expected 50 --> |
| Player. Liquid Ooze. Abra starts at 100 HP. | Abra ends with 86 HP. | Abra ends with 93 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_liquid_ooze_hurts_at_full_hp --> <!-- observed 93, expected 86 --> |
| Player. Eevee enters with Big Root. | Eevee ends with 48 HP. | Eevee ends with 39 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_the_replacement_uses_its_own_big_root --> <!-- observed 39, expected 48 --> |
| Player. Eevee enters without the previous member’s Big Root. | Eevee ends with 44 HP. | Eevee ends with 37 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::player_the_replacement_cannot_use_the_previous_big_root --> <!-- observed 37, expected 44 --> |
| Opponent. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_a_healthy_target_supplies_fourteen_hp --> <!-- observed 47, expected 54 --> |
| Opponent. Big Root. Tentacool loses 14 HP. | Abra ends with 58 HP. | Abra ends with 49 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_big_root_increases_recovery_to_eighteen --> <!-- observed 49, expected 58 --> |
| Opponent. Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 26 HP. | Abra ends with 33 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_liquid_ooze_removes_fourteen_hp --> <!-- observed 33, expected 26 --> |
| Opponent. Big Root and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 22 HP. | Abra ends with 31 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_big_root_increases_ooze_damage_to_eighteen --> <!-- observed 31, expected 22 --> |
| Opponent. Magic Guard and Liquid Ooze. Tentacool loses 14 HP. | Abra ends with 40 HP. | Abra ends with 33 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_magic_guard_stops_liquid_ooze --> <!-- observed 33, expected 40 --> |
| Opponent. Magic Guard. Tentacool loses 14 HP. | Abra ends with 54 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_magic_guard_allows_seed_recovery --> <!-- observed 47, expected 54 --> |
| Opponent. Tentacool has 8 HP. | Abra ends with 48 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_recovery_uses_the_last_eight_hp --> <!-- observed 47, expected 48 --> |
| Opponent. Tentacool has 1 HP. | Abra ends with 41 HP. | Abra ends with 47 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_recovery_uses_the_last_hp --> <!-- observed 47, expected 41 --> |
| Opponent. Liquid Ooze. Tentacool has 1 HP. | Abra ends with 39 HP. | Abra ends with 33 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_ooze_uses_the_last_hp --> <!-- observed 33, expected 39 --> |
| Opponent. Big Root. Tentacool has 8 HP. | Abra ends with 50 HP. | Abra ends with 49 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_big_root_applies_to_the_last_eight_hp --> <!-- observed 49, expected 50 --> |
| Opponent. Liquid Ooze. Abra starts at 100 HP. | Abra ends with 86 HP. | Abra ends with 93 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_liquid_ooze_hurts_at_full_hp --> <!-- observed 93, expected 86 --> |
| Opponent. Eevee enters with Big Root. | Eevee ends with 48 HP. | Eevee ends with 39 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_the_replacement_uses_its_own_big_root --> <!-- observed 39, expected 48 --> |
| Opponent. Eevee enters without the previous member’s Big Root. | Eevee ends with 44 HP. | Eevee ends with 37 HP. | [8d20fd09][game-8d20fd09] <!-- test health::leech_seed::opponent_the_replacement_cannot_use_the_previous_big_root --> <!-- observed 37, expected 44 --> |

| Control that passed | Expected and actual result |
| --- | --- |
| HP loss from a hit on Snorlax at 235 HP | Snorlax loses 29 HP. |
| HP loss and recovery after a miss | Snorlax loses 0 HP. The recipient gains 0 HP. |
| Abra starts at 98 HP. Tentacool loses 14 HP. | Abra stops at 100 HP. |
| Abra starts at 1 HP. Tentacool has Liquid Ooze. | Abra faints. |
| The target has Magic Guard. | The seed stays on the target. Both members keep their HP. |
| The target uses Protect, uses Substitute, or has the Grass type. | The move fails. The seed removes no HP. |

**Diagnostic data.** The [game routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L535) uses the HP absorption calculation.

The [end of turn routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L530-L552) starts with 1/8 of maximum HP.
It uses the [move calculation](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L5165-L5169) to divide this amount by two.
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
| Kingdra, active record immediately after evolution during battle | No item | Dragon Scale | [8d20fd09][game-8d20fd09] <!-- test evolution::during_battle_consumes_the_dragon_scale --> <!-- observed DRAGON_SCALE, expected NO_ITEM --> |
| Kingdra, party record after victory with evolution during battle | No item | Dragon Scale | [8d20fd09][game-8d20fd09] <!-- test evolution::during_battle_does_not_restore_the_dragon_scale_on_exit --> <!-- observed DRAGON_SCALE, expected NO_ITEM --> |
| Steelix, active record immediately after evolution during battle | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::active_steelix_loses_the_metal_coat_during_battle --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Steelix, backup immediately after evolution during battle | No item (0) | Metal Coat (129) | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::evolution_clears_the_matching_item_backup --> <!-- observed 129, expected 0 --> |
| Steelix, active record for evolution after battle | No item (0) | Metal Coat (129) | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::after_battle_clears_the_active_item_record --> <!-- observed 129, expected 0 --> |
| Steelix, backup for evolution after battle | No item (0) | Metal Coat (129) | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::after_battle_clears_the_matching_item_backup --> <!-- observed 129, expected 0 --> |
| Steelix, original party slot after evolution on the bench and victory | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::bench_evolution_consumes_only_the_item_in_the_original_slot --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Steelix, active record after Trick supplies the Metal Coat | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::evolution_consumes_the_active_item_from_trick --> <!-- observed METAL_COAT, expected NO_ITEM --> |

### Sixteen failures in the party after victory

In the [held item tests](../tests/battles/evolution/held.rs), each member evolves during battle.
Each check reads the party slot after victory.

| Failed check | Expected item after victory | Actual item after victory | Game commit |
| --- | --- | --- | --- |
| Poliwhirl to Politoed | No item | King's Rock | [8d20fd09][game-8d20fd09] <!-- test evolution::held::poliwhirl::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Slowpoke to Slowking | No item | King's Rock | [8d20fd09][game-8d20fd09] <!-- test evolution::held::slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Galarian Slowpoke to Galarian Slowking | No item | King's Rock | [8d20fd09][game-8d20fd09] <!-- test evolution::held::galarian_slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed KINGS_ROCK, expected NO_ITEM --> |
| Onix to Steelix | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::held::onix::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Koffing to Galarian Weezing | No item | Charcoal | [8d20fd09][game-8d20fd09] <!-- test evolution::held::koffing::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed CHARCOAL, expected NO_ITEM --> |
| Rhydon to Rhyperior | No item | Protector | [8d20fd09][game-8d20fd09] <!-- test evolution::held::rhydon::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed PROTECTOR, expected NO_ITEM --> |
| Scyther to Scizor | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::held::scyther_metal_coat::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed METAL_COAT, expected NO_ITEM --> |
| Scyther to Kleavor | No item | Hard Stone | [8d20fd09][game-8d20fd09] <!-- test evolution::held::scyther_hard_stone::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed HARD_STONE, expected NO_ITEM --> |
| Electabuzz to Electivire | No item | Electirizer | [8d20fd09][game-8d20fd09] <!-- test evolution::held::electabuzz::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed ELECTIRIZER, expected NO_ITEM --> |
| Magmar to Magmortar | No item | Magmarizer | [8d20fd09][game-8d20fd09] <!-- test evolution::held::magmar::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed MAGMARIZER, expected NO_ITEM --> |
| Porygon to Porygon2 | No item | Up-Grade | [8d20fd09][game-8d20fd09] <!-- test evolution::held::porygon::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed UPGRADE, expected NO_ITEM --> |
| Porygon2 to Porygon-Z | No item | Dubious Disc | [8d20fd09][game-8d20fd09] <!-- test evolution::held::porygon2::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed DUBIOUS_DISC, expected NO_ITEM --> |
| Gligar to Gliscor | No item | Razor Fang | [8d20fd09][game-8d20fd09] <!-- test evolution::held::gligar::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_FANG, expected NO_ITEM --> |
| Sneasel to Weavile | No item | Razor Claw | [8d20fd09][game-8d20fd09] <!-- test evolution::held::sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_CLAW, expected NO_ITEM --> |
| Hisuian Sneasel to Sneasler | No item | Razor Claw | [8d20fd09][game-8d20fd09] <!-- test evolution::held::hisuian_sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed RAZOR_CLAW, expected NO_ITEM --> |
| Happiny to Chansey | No item | Oval Stone | [8d20fd09][game-8d20fd09] <!-- test evolution::held::happiny::item_stays_consumed_on_exit_after_mid_battle_evolution --> <!-- observed OVAL_STONE, expected NO_ITEM --> |

### Controls that passed on the reference game

| Control that passed | Expected and actual result |
| --- | --- |
| Kingdra, party record immediately after evolution during battle | No item |
| Kingdra, party record when evolution occurs after battle | No item |
| The 16 members above, party record when evolution occurs after battle | No item |
| Eevee stays active while Onix evolves on the bench. | Eevee keeps its own Metal Coat. |
| Bulbasaur evolves with Leftovers. | Ivysaur keeps Leftovers. |

**Other build.** [PR 1785](https://github.com/Rangi42/polishedcrystal/pull/1785) passed all 24 item checks at [d9aaae81](https://github.com/Rangi42/polishedcrystal/commit/d9aaae81a675fd27cf9c5096203c7cd4451ff4cd).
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
A new failure, a new pass, or a change in the failure message or values stops the job.
A build error, an incomplete run, or a failure in the usual group also stops the job.

[game-8d20fd09]: https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194
