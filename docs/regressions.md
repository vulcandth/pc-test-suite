# Separate regression tests

**34 checks failed on [reference game 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194).**
Each row in a failure table shows one failed check.
The **Expected** column gives the rule that the test checks.
The **Actual** column gives the result from the reference game.
The control tables show only tests that passed.
Results from other builds have a separate label.

| Test group | Failed checks | Difference on the reference game |
| --- | ---: | --- |
| [Innards Out](#innards-out) | 1 | The game stops before it can remove HP from the attacker. |
| [Magic Bounce](#magic-bounce) | 3 | The game uses all PP, shows the wrong move, and does not apply Growl to the attacker. |
| [Weak Armor](#weak-armor) | 2 | Neither stat changes after a physical hit. |
| [Cud Chew](#cud-chew) | 2 | The second use of an Oran Berry restores too many HP. |
| [Leech Seed](#leech-seed) | 2 | The recipient gets less HP than the target loses. The game rule needs confirmation. |
| [Held items after evolution](#held-items-after-evolution) | 24 | The active record or the backup keeps the item. Some items return after victory. |

## Innards Out

[Quick Attack](../tests/battles/abilities/innards_out.rs) causes Victreebel to faint at 10 HP.
[Innards Out](https://pokemondb.net/ability/innards-out) must remove the same number of HP from Snorlax.

| Failed check | Expected | Actual |
| --- | --- | --- |
| HP loss for Snorlax | Snorlax loses 10 HP. The battle ends. | The game stops with error 001 (`rst 38h`) before HP loss. |

| Control that passed | Expected and actual result |
| --- | --- |
| Victreebel has Chlorophyll. | Snorlax loses 0 HP. The battle ends. |
| Victreebel has Innards Out and survives. | Snorlax loses 0 HP. The next turn starts. |

**Cause.** The [call in InnardsOutAbility](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L609-L611) uses address `4ae6` in bank `20`.
This address contains `BattleText_UserAteItem`.
The routine `GetFutureSightUser` is in bank `0d` at the same address.

**Other build.** A temporary build used `farcall GetFutureSightUser` in this routine.
This was the only source change.
All three tests passed. Snorlax lost 10 HP in the knockout test.

## Magic Bounce

In the [tests for issue 1763](../tests/battles/abilities/magic_bounce.rs), Espeon uses Splash first.
Eevee then uses Growl with 3 PP.
[Magic Bounce](https://www.polisheddex.app/abilities/magicbounce) must reflect Growl once.
Refer to [issue 1763](https://github.com/Rangi42/polishedcrystal/issues/1763).

| Failed check | Expected | Actual |
| --- | --- | --- |
| PP for Growl after the turn | 2 PP remain. | 0 PP remain. |
| Attack change for Eevee | −1 stage | 0 stages |
| Message `Foe Eevee used Splash!` | 0 occurrences | 3 occurrences |

| Control that passed | Expected and actual result |
| --- | --- |
| Espeon has Magic Bounce. | The Attack of Espeon does not decrease. |
| Espeon has Synchronize. | Growl costs 1 PP. Only the Attack of Espeon decreases. |
| Eevee uses Tackle against Magic Bounce. | Espeon loses HP. |

## Weak Armor

In the [tests](../tests/battles/abilities/weak_armor.rs), Tackle removes HP from Kabuto.
[Weak Armor](https://www.polisheddex.app/abilities/weakarmor) must change two stats after a physical hit.

| Failed check | Expected | Actual |
| --- | --- | --- |
| Defense change after Tackle | −1 stage | 0 stages |
| Speed change after Tackle | +2 stages | 0 stages |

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

| Failed check | Expected | Actual |
| --- | --- | --- |
| Second Oran Berry at 80 HP | Gain 10 HP. End with 90 HP. | Gain 80 HP. End with 160 HP. |
| Second Oran Berry at 50 HP | Gain 10 HP. End with 60 HP. | Gain 50 HP. End with 100 HP. |

| Control that passed | Expected and actual result |
| --- | --- |
| First Oran Berry at 70 HP | HP increases to 80. |
| Time of the Cud Chew message | The message occurs on turn 2 only. |
| Second Sitrus Berry at 88 HP | HP increases to 136. |
| Either berry without Cud Chew | The second recovery does not occur. |

## Leech Seed

**The rule for Polished Crystal needs confirmation.**
The [standard rule](https://pokemondb.net/move/leech-seed) gives the recipient the HP that the target loses.
The [PolishedDex entry](https://www.polisheddex.app/moves/leechseed) does not specify the amount of recovery.
In both [tests](../tests/battles/leech_seed.rs), Snorlax loses 29 HP.

| Failed check | Expected under the standard rule | Actual |
| --- | --- | --- |
| Recovery for Venusaur at 30 HP | Gain 29 HP. End with 59 HP. | Gain 14 HP. End with 44 HP. |
| Recovery for Eevee at 20 HP after a switch | Gain 29 HP. End with 49 HP. | Gain 14 HP. End with 34 HP. |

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

| Failed check | Expected | Actual |
| --- | --- | --- |
| Kingdra, active record immediately after evolution during battle | No item | Dragon Scale |
| Kingdra, party record after victory with evolution during battle | No item | Dragon Scale |
| Steelix, active record immediately after evolution during battle | No item | Metal Coat |
| Steelix, backup immediately after evolution during battle | No item (0) | Metal Coat (129) |
| Steelix, active record for evolution after battle | No item (0) | Metal Coat (129) |
| Steelix, backup for evolution after battle | No item (0) | Metal Coat (129) |
| Steelix, original party slot after evolution on the bench and victory | No item | Metal Coat |
| Steelix, active record after Trick supplies the Metal Coat | No item | Metal Coat |

### Sixteen failures in the party after victory

In the [held item tests](../tests/battles/evolution/held.rs), each member evolves during battle.
Each check reads the party slot after victory.

| Failed check | Expected item after victory | Actual item after victory |
| --- | --- | --- |
| Poliwhirl to Politoed | No item | King's Rock |
| Slowpoke to Slowking | No item | King's Rock |
| Galarian Slowpoke to Galarian Slowking | No item | King's Rock |
| Onix to Steelix | No item | Metal Coat |
| Koffing to Galarian Weezing | No item | Charcoal |
| Rhydon to Rhyperior | No item | Protector |
| Scyther to Scizor | No item | Metal Coat |
| Scyther to Kleavor | No item | Hard Stone |
| Electabuzz to Electivire | No item | Electirizer |
| Magmar to Magmortar | No item | Magmarizer |
| Porygon to Porygon2 | No item | Up-Grade |
| Porygon2 to Porygon-Z | No item | Dubious Disc |
| Gligar to Gliscor | No item | Razor Fang |
| Sneasel to Weavile | No item | Razor Claw |
| Hisuian Sneasel to Sneasler | No item | Razor Claw |
| Happiny to Chansey | No item | Oval Stone |

### Controls that passed on the reference game

| Control that passed | Expected and actual result |
| --- | --- |
| Kingdra, party record immediately after evolution during battle | No item |
| Kingdra, party record when evolution occurs after battle | No item |
| The 16 members above, party record when evolution occurs after battle | No item |
| Eevee stays active while Onix evolves on the bench. | Eevee keeps its own Metal Coat. |
| Bulbasaur evolves with Leftovers. | Ivysaur keeps Leftovers. |

**Other build.** [PR 1785](https://github.com/Rangi42/polishedcrystal/pull/1785) passed all 24 item checks that failed on the reference game.
Refer to the [procedure for the PR build](mechanics.md#check-the-proposed-correction).

## Check a difference

1. Start the control tests with `cargo battle`.
2. Use `cargo regressions` to start all the separate tests.
3. To select one group, use a filter. For example, use `cargo regressions abilities::magic_bounce::`.
4. To include the controls, use `cargo battle abilities::magic_bounce:: -- --include-ignored`.
5. Open the [failure files](../README.md#examine-a-failure).
6. Compare the test output with the applicable table.
7. If the test passes on a new revision, check the controls again.
8. Remove the `ignore` attribute when the reference game has the correction.

A failure gives `cargo regressions` a nonzero exit code.
The [GitHub job](../.github/workflows/test.yml) reports these results in its summary.
A difference in this group does not stop the job.
A build error, an incomplete run, or a failure in the usual group stops the job.
