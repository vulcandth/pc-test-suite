# Battle tests

## Teams

Use `Battle::new(player, opponent)?` for a battle with the default options.
The game sends the first member of each team into battle.
The first snapshot includes the effects of the abilities that operate at entry.

A team can be one `Mon`, an array, or a vector.
A team has one to six members.
The first slot is 1.
Each member has one to four different moves.
The test software permits a move that the species cannot usually learn.

Use `pc_test_suite::prelude::*` to get the [game constants](../src/ids.rs).
Use a prefix for an item, an ability, a nature, or a type.
For example, `item::LEFTOVERS` specifies the held item Leftovers.

| Parameter | Default | Example |
| --- | --- | --- |
| Level | 50 | `.level(37)` |
| Hit points (HP) | Maximum HP | `.hp(20)` |
| Power points (PP) | Base PP for the move | `.pp(GROWL, 2)` |
| Experience points (XP) | Minimum XP for the level | `.xp_to_next(1)` |
| Status | Healthy | `.status(Status::Burn)` |
| Held item | No item | `.item(item::LEFTOVERS)` |
| Ability | First ability of the species | `.ability(ability::MAGIC_GUARD)` |
| Nature | Hardy | `.nature(nature::ADAMANT)` |
| Form | 1 | `.form(2)` |
| Sex flag | Male | `.female(true)` |
| Happiness | 70 | `.happiness(160)` |
| Determinant values (DVs) | 15 for each stat | `.dvs([15, 0, 15, 15, 15, 15])` |
| Effort values (EVs) | 0 for each stat | `.evs([4, 252, 0, 252, 0, 0])` |

The order for DVs and EVs is HP, Attack, Defense, Speed, Special Attack, and Special Defense.
The limit is 252 EVs for one stat and 510 EVs for the member.
The ability must be available for the species and form.

## Turn sequence

Each `turn` call specifies one action for each side.
The game calculates the speed, priority, damage, PP, and effects at the end of the turn.

| Action | Example |
| --- | --- |
| Select a move for each side. | `b.turn(TACKLE, GROWL)?;` |
| Change the active member of the opponent team. | `b.turn(GROWL, switch(2))?;` |
| Continue a two-turn move or a recharge. | `b.turn(Continue, SPLASH)?;` |
| Use Struggle when all moves are unavailable. | `b.turn(STRUGGLE, SPLASH)?;` |
| Select the replacement for a fainted member. | `b.send_in(Player, 3).turn(SPLASH, QUICK_ATTACK)?;` |

For a replacement, the default is the first available member on the bench.
For a forced random switch, the game selects the member.
If the game does not use a replacement selection, the turn fails.

## Snapshots

Use `let t = b.turn(TACKLE, SPLASH)?;` to keep the result of a turn.
The snapshots stay the same after subsequent turns.

| Field | Information |
| --- | --- |
| `t.number` | The turn number. The first turn is 1. |
| `t.first` | The side that acts first. |
| `t.before` | The state before either action. |
| `t.after_first` | The state before the second action. |
| `t.before_residual` | The state before effects such as poison and Leftovers. |
| `t.after` | The state at the next turn or at the battle result. |

If an action ends the battle, the subsequent snapshots show the final state of that turn.
For the last turn, `b.player()` and `b.opponent()` give the active members.
The stage of a stat is between −6 and +6. A value of 0 is neutral.

```rust
let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), mon(SNORLAX, [RECOVER]))?;
let t = b.turn(DRAGON_RAGE, RECOVER)?;
assert_eq!(t.before.opponent.hp - t.after_first.opponent.hp, 40);
```

For a member on the bench, use `b.party(Player, 2)?`.
For the field, use `b.state().weather` or `b.state().trick_room`.
To read a different byte from the game, use its symbol name.
For example, `b.emulator().byte("wPlayerProtectCount")?` gives the Protect counter.

## Experience and evolution

The default battle does not give XP.
The `evolution` option enables XP.
The game uses its own XP formula.
The `xp_to_next(1)` option puts a member one point below the next level.

| Option | When the game checks for evolution |
| --- | --- |
| `Evolution::DuringBattle` | After a level increase if the opponent has another member. For the final knockout, the game waits until victory. |
| `Evolution::AfterBattle` | After victory. |

1. Set the level and the XP for the member.
2. Select the evolution option.
3. If the item has a time limit, set the time of day.
4. Start the battle.
5. Do one turn for each knockout.
6. After a victory, use `b.finish()?;` to complete the battle.
7. Examine the party with `b.party(Player, 1)?`.

```rust
use pc_test_suite::prelude::*;

#[test]
fn seadra_uses_the_dragon_scale_after_victory() -> Result<()> {
    let player = mon(SEADRA, [QUICK_ATTACK])
        .level(40)
        .xp_to_next(1)
        .item(item::DRAGON_SCALE);
    let target = mon(MAGIKARP, [SPLASH]).level(5).hp(1);
    let mut b = Battle::builder(player, [target.clone(), target])
        .evolution(Evolution::AfterBattle)
        .time_of_day(TimeOfDay::Day)
        .start()?;

    b.turn(QUICK_ATTACK, SPLASH)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.finish()?;
    let member = b.party(Player, 1)?;
    assert_eq!((member.species, member.item), (KINGDRA, item::NO_ITEM));
    Ok(())
}
```

The time options are `Morning`, `Day`, `Evening`, and `Night`.
The default is `TimeOfDay::Morning`.
The `finish` call does not change the snapshots of the last turn.
Use `b.experience(Player, 1)?` to get the XP of a party member.

## Random values

The initial seed is `0x50435453`.
Use `Battle::builder(player, opponent).seed(42).start()?` to change the seed.
The game also reads the hardware divider.
For a repeat test, use the same game build, options, and actions.

The `rolls` method supplies return bytes to `BattleRandom` for one turn.
The game can reject a value and request another value.
After the last byte, the game supplies the next random values.
If a byte remains at the end of the turn, the test fails.

```rust
let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
b.rolls([90]).turn(THUNDER_WAVE, SPLASH)?;
assert_eq!(b.opponent().status, Status::Healthy);
```

Refer to the [random value tests](../tests/battles/rng.rs) for the adjacent hit and miss values.

## Limits

The test software supplies the menu selections and the opponent actions.
It does not test the trainer decision logic, the Bag menu, or map events.
The game uses the Set battle style, abilities, natures, and separate physical and special moves.
The test software sets automatic text advance and stops battle scene animations.
An error stops the battle. Start a new battle after an error.
