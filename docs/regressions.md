# Separate regression tests

The [reference game](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194) gives the results below.
Each test keeps the expected result.
The `ignore` attribute puts the test in a separate group.
A failure in this group can show a game defect or a difference in the rules.

## Check a difference

1. Start the control tests with `cargo battle`.
2. Use `cargo regressions` to start the separate tests.
3. To select one group, add a filter. For example, use `cargo regressions abilities::magic_bounce::`.
4. Compare the output with the data below.
5. Open the [failure files](../README.md#examine-a-failure).
6. If the test passes on a new revision, check the controls again.
7. Remove the `ignore` attribute when the reference game has the correction.

A failure gives `cargo regressions` a nonzero exit code.
The [GitHub job](../.github/workflows/test.yml) reports these results in its summary.
A known difference does not stop this job.
A build error, an incomplete run, or a failure in the usual group stops the job.

## Held items after evolution

[Issue 1784](https://github.com/Rangi42/polishedcrystal/issues/1784) describes the item that returns after evolution.
The [tests](../tests/battles/evolution/consumption.rs) check the active member, the party, and the item backup.
They include the two options for the time of evolution.
The [procedure for PR 1785](mechanics.md#check-the-proposed-correction) includes all the separate evolution tests.

## Magic Bounce

Use `cargo battle abilities::magic_bounce:: -- --include-ignored`.
The [tests](../tests/battles/abilities/magic_bounce.rs) give Eevee 3 PP for Growl.
Espeon uses Splash first.
[Magic Bounce](https://www.polisheddex.app/abilities/magicbounce) must reflect Growl once.
Eevee must have 2 PP and an Attack change of −1.

The game uses all 3 PP. The Attack change is 0.
The game shows `Foe Eevee used Splash!` three times.
With Synchronize, Eevee uses 1 PP and the Attack of Espeon decreases.
Refer to [issue 1763](https://github.com/Rangi42/polishedcrystal/issues/1763).

## Weak Armor

Use `cargo battle abilities::weak_armor:: -- --include-ignored`.
A physical hit must decrease Defense by one stage and increase Speed by two stages.
Refer to [Weak Armor](https://www.polisheddex.app/abilities/weakarmor).

In the [tests](../tests/battles/abilities/weak_armor.rs), Tackle removes HP from Kabuto.
Both stages stay at 0.
The controls use Water Gun or Swift Swim.
A separate test with the game menu gave the same result on each side.
At the start of `WeakArmorAbility`, register B had the ability number 112.
The category of Tackle was 0.

## Cud Chew

Use `cargo battle abilities::cud_chew:: -- --include-ignored`.
[Cud Chew](https://pokemondb.net/ability/cud-chew) must repeat the berry effect at the end of the next turn.
The [tests](../tests/battles/abilities/cud_chew.rs) use Dragon Rage to start the first recovery.

| Berry | HP after the hit | HP after the first use | Expected final HP | Actual final HP |
| --- | ---: | ---: | ---: | ---: |
| Oran | 70 | 80 | 90 | 160 |
| Oran | 40 | 50 | 60 | 100 |
| Sitrus | 40 | 88 | 136 | 136 |

The first Oran Berry restores 10 HP.
The second use doubles the current HP in both examples.
Without Cud Chew, the second recovery does not occur.

## Innards Out

Use `cargo battle abilities::innards_out:: -- --include-ignored`.
The [test](../tests/battles/abilities/innards_out.rs) gives Victreebel 10 HP.
Quick Attack causes Victreebel to faint.
[Innards Out](https://pokemondb.net/ability/innards-out) must remove 10 HP from Snorlax.

The game stops with error 1 on either side.
A [call in InnardsOutAbility](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/abilities.asm#L609-L611) uses address `4ae6` in bank `20`.
This address contains `BattleText_UserAteItem`.
The routine `GetFutureSightUser` is in bank `0d` at the same address.
The controls use Chlorophyll or a target that survives.

## Leech Seed

Use `cargo battle leech_seed:: -- --include-ignored`.
The [standard rule](https://pokemondb.net/move/leech-seed) gives the recipient the HP that the target loses.
The [PolishedDex entry](https://www.polisheddex.app/moves/leechseed) does not specify the amount of recovery.
The intended amount in Polished Crystal needs confirmation.

In the [tests](../tests/battles/leech_seed.rs), Snorlax loses 29 HP.
Venusaur or its replacement receives 14 HP.
The [game routine](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/endturn.asm#L535) uses the HP absorption calculation.
A miss prevents both the HP loss and the recovery.
