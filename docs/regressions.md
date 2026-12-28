# Separate regression tests

**57 checks failed on [reference game 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194).**
Each row in a failure table shows one failed check.
The **Expected** column gives the rule that the test checks.
The **Actual** column gives the result from the reference game.
The **Game commit** column links to the exact game source for that observation.
The control tables show only tests that passed.
Results from other builds have a separate label.

| Test group | Failed checks | Difference on the reference game |
| --- | ---: | --- |
| [Innards Out](#innards-out) | 1 | The game stops before it can remove HP from the attacker. |
| [Magic Bounce](#magic-bounce) | 3 | The game uses all PP, shows the wrong move, and does not apply Growl to the attacker. |
| [Weak Armor](#weak-armor) | 2 | Neither stat changes after a physical hit. |
| [Cud Chew](#cud-chew) | 2 | The second use of an Oran Berry restores too many HP. |
| [Pain Split](#pain-split) | 3 | The HP transfer occurs through Protect and a substitute. |
| [Brave Bird](#brave-bird) | 1 | Recoil is less than one third of the damage. The game rule needs confirmation. |
| [Skill Swap](#skill-swap) | 2 | Both abilities change after the target uses Protect. |
| [Sleep Talk](#sleep-talk) | 2 | An empty move slot changes the move that Sleep Talk uses. |
| [Return](#return) | 1 | At zero friendship, Return causes only 1 HP of damage. The game rule needs confirmation. |
| [Speed with effort value items](#speed-with-effort-value-items) | 14 | All seven items leave Speed unchanged. The holder acts too early. |
| [Leech Seed](#leech-seed) | 2 | The recipient gets less HP than the target loses. The game rule needs confirmation. |
| [Held items after evolution](#held-items-after-evolution) | 24 | The active record or the backup keeps the item. Some items return after victory. |

## Innards Out

[Quick Attack](../tests/battles/abilities/innards_out.rs) causes Victreebel to faint at 10 HP.
[Innards Out](https://pokemondb.net/ability/innards-out) must remove the same number of HP from Snorlax.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| HP loss for Snorlax | Snorlax loses 10 HP. The battle ends. | The game stops with error 001 (`rst 38h`) before HP loss. | [8d20fd09][game-8d20fd09] <!-- test abilities::innards_out::attacker_loses_the_targets_remaining_hp --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Victreebel has Chlorophyll. | Snorlax loses 0 HP. The battle ends. |
| Victreebel has Innards Out and survives. | Snorlax loses 0 HP. The next turn starts. |

**Cause.** The [call in InnardsOutAbility](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L609-L611) uses address `4ae6` in bank `20`.
This address contains `BattleText_UserAteItem`.
The routine `GetFutureSightUser` is in bank `0d` at the same address.

**Other build.** A temporary build from [8d20fd09][game-8d20fd09] used `farcall GetFutureSightUser` in this routine.
This was the only source change.
All three tests passed. Snorlax lost 10 HP in the knockout test.

## Magic Bounce

In the [tests for issue 1763](../tests/battles/abilities/magic_bounce.rs), Espeon uses Splash first.
Eevee then uses Growl with 3 PP.
[Magic Bounce](https://www.polisheddex.app/abilities/magicbounce) must reflect Growl once.
Refer to [issue 1763](https://github.com/Rangi42/polishedcrystal/issues/1763).

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| PP for Growl after the turn | 2 PP remain. | 0 PP remain. | [8d20fd09][game-8d20fd09] <!-- test abilities::magic_bounce::reflected_move_costs_one_pp --> |
| Attack change for Eevee | −1 stage | 0 stages | [8d20fd09][game-8d20fd09] <!-- test abilities::magic_bounce::reflects_growl --> |
| Message `Foe Eevee used Splash!` | 0 occurrences | 3 occurrences | [8d20fd09][game-8d20fd09] <!-- test abilities::magic_bounce::reflection_does_not_announce_the_targets_move_for_the_foe --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Espeon has Magic Bounce. | The Attack of Espeon does not decrease. |
| Espeon has Synchronize. | Growl costs 1 PP. Only the Attack of Espeon decreases. |
| Eevee uses Tackle against Magic Bounce. | Espeon loses HP. |

## Weak Armor

In the [tests](../tests/battles/abilities/weak_armor.rs), Tackle removes HP from Kabuto.
[Weak Armor](https://www.polisheddex.app/abilities/weakarmor) must change two stats after a physical hit.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Defense change after Tackle | −1 stage | 0 stages | [8d20fd09][game-8d20fd09] <!-- test abilities::weak_armor::physical_damage_lowers_defense --> |
| Speed change after Tackle | +2 stages | 0 stages | [8d20fd09][game-8d20fd09] <!-- test abilities::weak_armor::physical_damage_raises_speed_by_two --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Water Gun hits Kabuto with Weak Armor. | Defense and Speed stay at 0 stages. |
| Tackle hits Kabuto with Swift Swim. | Defense and Speed stay at 0 stages. |

**Diagnostic data.** The same two checks failed with the game menu on each side.
At the start of `WeakArmorAbility`, register B had the ability number 112.
The category of Tackle was 0.

## Cud Chew

[Cud Chew](https://pokemondb.net/ability/cud-chew) must repeat the berry effect at the end of the next turn.
In the [tests](../tests/battles/abilities/cud_chew.rs), Dragon Rage causes the first use of the berry.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Second Oran Berry at 80 HP | Gain 10 HP. End with 90 HP. | Gain 80 HP. End with 160 HP. | [8d20fd09][game-8d20fd09] <!-- test abilities::cud_chew::restores_ten_more_hp_on_the_next_turn --> |
| Second Oran Berry at 50 HP | Gain 10 HP. End with 60 HP. | Gain 50 HP. End with 100 HP. | [8d20fd09][game-8d20fd09] <!-- test abilities::cud_chew::the_second_oran_heal_is_independent_of_hp --> |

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

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Squirtle uses Protect against Gastly. | 40 HP and 100 HP | 70 HP and 70 HP | [8d20fd09][game-8d20fd09] <!-- test moves::pain_split::protect_prevents_the_hp_transfer --> |
| Gastly uses Pain Split against the player with Protect. | 100 HP and 40 HP | 70 HP and 70 HP | [8d20fd09][game-8d20fd09] <!-- test moves::pain_split::protect_prevents_the_transfer_to_the_opponent --> |
| Squirtle has a substitute before Pain Split. | 40 HP and 90 HP | 65 HP and 65 HP | [8d20fd09][game-8d20fd09] <!-- test moves::pain_split::a_substitute_prevents_the_hp_transfer --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Neither side uses Protect. | 40 HP and 100 HP become 70 HP and 70 HP on either side. |
| Gastly is underground. | 40 HP and 100 HP stay the same. |
| Squirtle uses Protect against Tackle. | Squirtle loses 0 HP. |

**Diagnostic data.** The game shows `Foe Squirtle protected itself!` before `The battlers shared pain!`.
The [move routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/pain_split.asm#L1-L6) checks for a hidden target.
The [hidden target check](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L6483-L6487) covers Fly and Dig.

## Brave Bird

**The rule for Polished Crystal needs confirmation.**
The [standard rule](https://pokemondb.net/move/brave-bird) specifies recoil of one third of the damage.
The [game features](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#battle-mechanics) specify this amount for Double-Edge and Flare Blitz.
They do not specify the amount for Brave Bird.

| Failed check | Expected under the standard rule | Actual | Game commit |
| --- | --- | --- | --- |
| [Brave Bird](../tests/battles/moves/brave_bird.rs) removes 118 HP from Snorlax. | Aerodactyl loses 39 HP. | Aerodactyl loses 29 HP. | [8d20fd09][game-8d20fd09] <!-- test moves::brave_bird::recoil_costs_one_third_of_damage --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Aerodactyl has Rock Head. | Aerodactyl loses 0 HP. |
| Aerodactyl uses Double-Edge without Rock Head. | Recoil is one third of the damage. |

## Skill Swap

In the [tests](../tests/battles/moves/skill_swap.rs), Eevee has Run Away and Koffing has Levitate.
[Skill Swap](https://bulbapedia.bulbagarden.net/wiki/Skill_Swap_(move)) must respect Protect.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Ability of Eevee after Koffing uses Protect | Run Away | Levitate | [8d20fd09][game-8d20fd09] <!-- test moves::skill_swap::protect_keeps_the_users_original_ability --> |
| Ability of Koffing after it uses Protect | Levitate | Run Away | [8d20fd09][game-8d20fd09] <!-- test moves::skill_swap::protect_keeps_the_opponents_original_ability --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Koffing uses Splash. | Eevee gets Levitate. |
| Koffing uses Splash. | Koffing gets Run Away. |

**Diagnostic data.** The game shows `Foe Koffing protected itself!` before `The battlers swapped abilities!`.

## Sleep Talk

The [tests](../tests/battles/moves/sleep_talk.rs) put Sleep Talk in slot 1 and Swords Dance in slot 2.
[Swords Dance is the only possible selection](https://pokemondb.net/move/sleep-talk).
The user is asleep.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Two moves | Swords Dance. Attack +2. | Empty slot 4. Attack 0. | [8d20fd09][game-8d20fd09] <!-- test moves::sleep_talk::uses_the_other_move_during_sleep --> |
| Three moves, with Dig in slot 3 | Swords Dance. Attack +2. | Dig. Attack 0. | [8d20fd09][game-8d20fd09] <!-- test moves::sleep_talk::uses_the_only_eligible_move_in_three_slots --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Four moves, with Dig and Fly in slots 3 and 4 | Sleep Talk selects Swords Dance. Attack increases by two stages. |
| The user is awake | Attack stays at stage 0. |

The battle menus gave the same three selections.
The [selection loop](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/sleep_talk.asm) stops at the first empty slot.
The next loop reads the flags as if all four slots had moves.

## Return

The [tests](../tests/battles/moves/return.rs) use Raichu at level 100 against Eevee at level 50 for the minimum value.
[Generation III and later games](https://bulbapedia.bulbagarden.net/wiki/Return_(move)) use a minimum power of 1.
Generation II permits zero power.
The intended minimum for Polished Crystal needs confirmation.

| Failed check | Expected | Actual | Game commit |
| --- | --- | --- | --- |
| Zero friendship | 3 or 4 HP of damage for power 1. | 1 HP of damage. | [8d20fd09][game-8d20fd09] <!-- test moves::r#return::minimum_power_at_zero_friendship --> |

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
| [Macho Brace](../tests/battles/items/macho_brace.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::macho_brace::halves_the_holders_speed --> |
| [Macho Brace](../tests/battles/items/macho_brace.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::macho_brace::the_holder_moves_after_eevee --> |
| [Power Weight](../tests/battles/items/power_weight.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_weight::halves_the_holders_speed --> |
| [Power Weight](../tests/battles/items/power_weight.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_weight::the_holder_moves_after_eevee --> |
| [Power Bracer](../tests/battles/items/power_bracer.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_bracer::halves_the_holders_speed --> |
| [Power Bracer](../tests/battles/items/power_bracer.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_bracer::the_holder_moves_after_eevee --> |
| [Power Belt](../tests/battles/items/power_belt.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_belt::halves_the_holders_speed --> |
| [Power Belt](../tests/battles/items/power_belt.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_belt::the_holder_moves_after_eevee --> |
| [Power Lens](../tests/battles/items/power_lens.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_lens::halves_the_holders_speed --> |
| [Power Lens](../tests/battles/items/power_lens.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_lens::the_holder_moves_after_eevee --> |
| [Power Band](../tests/battles/items/power_band.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_band::halves_the_holders_speed --> |
| [Power Band](../tests/battles/items/power_band.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_band::the_holder_moves_after_eevee --> |
| [Power Anklet](../tests/battles/items/power_anklet.rs) speed | 60 | 120 | [8d20fd09][game-8d20fd09] <!-- test items::power_anklet::halves_the_holders_speed --> |
| [Power Anklet](../tests/battles/items/power_anklet.rs) action order | Eevee acts first. | Mew acts first. | [8d20fd09][game-8d20fd09] <!-- test items::power_anklet::the_holder_moves_after_eevee --> |

| Control that passed | Expected and actual result |
| --- | --- |
| Mew with no item | Speed is 120. Mew acts first. |
| Mew with Iron Ball | Eevee acts first. |
| Macho Brace after a win against Magikarp | The holder gets 2 Speed effort values. |
| Each Power item after a win against Magikarp | The holder gets 8 extra effort values for the applicable stat. The maximum is 252. |

The [item checks in `GetSpeed`](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm#L386-L411) include Iron Ball, Quick Powder, and Choice Scarf.
There is no check for the seven items in the failure table.

## Leech Seed

**The rule for Polished Crystal needs confirmation.**
The [standard rule](https://pokemondb.net/move/leech-seed) gives the recipient the HP that the target loses.
The [PolishedDex entry](https://www.polisheddex.app/moves/leechseed) does not specify the amount of recovery.
In both [tests](../tests/battles/moves/leech_seed.rs), Snorlax loses 29 HP.

| Failed check | Expected under the standard rule | Actual | Game commit |
| --- | --- | --- | --- |
| Recovery for Venusaur at 30 HP | Gain 29 HP. End with 59 HP. | Gain 14 HP. End with 44 HP. | [8d20fd09][game-8d20fd09] <!-- test moves::leech_seed::seed_heals_by_the_amount_lost --> |
| Recovery for Eevee at 20 HP after a switch | Gain 29 HP. End with 49 HP. | Gain 14 HP. End with 34 HP. | [8d20fd09][game-8d20fd09] <!-- test moves::leech_seed::seed_heals_the_replacement_by_the_full_amount --> |

| Control that passed | Expected and actual result |
| --- | --- |
| HP loss from a hit on Snorlax at 235 HP | Snorlax loses 29 HP. |
| HP loss and recovery after a miss | Snorlax loses 0 HP. The recipient gains 0 HP. |

**Diagnostic data.** The [game routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L535) uses the HP absorption calculation.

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
| Kingdra, active record immediately after evolution during battle | No item | Dragon Scale | [8d20fd09][game-8d20fd09] <!-- test evolution::during_battle_consumes_the_dragon_scale --> |
| Kingdra, party record after victory with evolution during battle | No item | Dragon Scale | [8d20fd09][game-8d20fd09] <!-- test evolution::during_battle_does_not_restore_the_dragon_scale_on_exit --> |
| Steelix, active record immediately after evolution during battle | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::active_steelix_loses_the_metal_coat_during_battle --> |
| Steelix, backup immediately after evolution during battle | No item (0) | Metal Coat (129) | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::evolution_clears_the_matching_item_backup --> |
| Steelix, active record for evolution after battle | No item (0) | Metal Coat (129) | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::after_battle_clears_the_active_item_record --> |
| Steelix, backup for evolution after battle | No item (0) | Metal Coat (129) | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::after_battle_clears_the_matching_item_backup --> |
| Steelix, original party slot after evolution on the bench and victory | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::bench_evolution_consumes_only_the_item_in_the_original_slot --> |
| Steelix, active record after Trick supplies the Metal Coat | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::consumption::evolution_consumes_the_active_item_from_trick --> |

### Sixteen failures in the party after victory

In the [held item tests](../tests/battles/evolution/held.rs), each member evolves during battle.
Each check reads the party slot after victory.

| Failed check | Expected item after victory | Actual item after victory | Game commit |
| --- | --- | --- | --- |
| Poliwhirl to Politoed | No item | King's Rock | [8d20fd09][game-8d20fd09] <!-- test evolution::held::poliwhirl::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Slowpoke to Slowking | No item | King's Rock | [8d20fd09][game-8d20fd09] <!-- test evolution::held::slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Galarian Slowpoke to Galarian Slowking | No item | King's Rock | [8d20fd09][game-8d20fd09] <!-- test evolution::held::galarian_slowpoke::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Onix to Steelix | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::held::onix::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Koffing to Galarian Weezing | No item | Charcoal | [8d20fd09][game-8d20fd09] <!-- test evolution::held::koffing::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Rhydon to Rhyperior | No item | Protector | [8d20fd09][game-8d20fd09] <!-- test evolution::held::rhydon::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Scyther to Scizor | No item | Metal Coat | [8d20fd09][game-8d20fd09] <!-- test evolution::held::scyther_metal_coat::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Scyther to Kleavor | No item | Hard Stone | [8d20fd09][game-8d20fd09] <!-- test evolution::held::scyther_hard_stone::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Electabuzz to Electivire | No item | Electirizer | [8d20fd09][game-8d20fd09] <!-- test evolution::held::electabuzz::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Magmar to Magmortar | No item | Magmarizer | [8d20fd09][game-8d20fd09] <!-- test evolution::held::magmar::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Porygon to Porygon2 | No item | Up-Grade | [8d20fd09][game-8d20fd09] <!-- test evolution::held::porygon::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Porygon2 to Porygon-Z | No item | Dubious Disc | [8d20fd09][game-8d20fd09] <!-- test evolution::held::porygon2::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Gligar to Gliscor | No item | Razor Fang | [8d20fd09][game-8d20fd09] <!-- test evolution::held::gligar::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Sneasel to Weavile | No item | Razor Claw | [8d20fd09][game-8d20fd09] <!-- test evolution::held::sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Hisuian Sneasel to Sneasler | No item | Razor Claw | [8d20fd09][game-8d20fd09] <!-- test evolution::held::hisuian_sneasel::item_stays_consumed_on_exit_after_mid_battle_evolution --> |
| Happiny to Chansey | No item | Oval Stone | [8d20fd09][game-8d20fd09] <!-- test evolution::held::happiny::item_stays_consumed_on_exit_after_mid_battle_evolution --> |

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
A difference in this group does not stop the job.
A build error, an incomplete run, or a failure in the usual group stops the job.

[game-8d20fd09]: https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194
