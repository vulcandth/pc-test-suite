# Battle tests

## Teams

Use `Battle::new(player, opponent)?` for a battle with the default options.
The game sends the first member of each team into battle.
The first snapshot includes the effects of the abilities that operate at entry.

A team can be one `Mon`, an array, or a vector.
A team has one to six members.
The first slot is 1.
The first member must have at least 1 HP.
Use `.hp(0)` for a reserve that has fainted.
Each member has one to four different moves.
The test software permits a move that the species cannot usually learn.

Use `egg(TEDDIURSA, [SCRATCH])` for an Egg in a reserve slot.
Specify the species that will hatch.
The Egg starts at level 1 with zero HP.
It cannot hold an item, lead the team, or enter the battle.
Use `member.is_egg` to identify the Egg.
Use `member.can_battle()` to check for a hatched member with positive HP.

Use `pc_test_suite::prelude::*` to get the [game constants](../src/ids.rs).
Use a prefix for an item, an ability, a nature, or a type.
For example, `item::LEFTOVERS` specifies the held item Leftovers.

| Parameter | Default | Example |
| --- | --- | --- |
| Level | 50 | `.level(37)` |
| Hit points (HP) | Maximum HP | `.hp(20)` |
| Power points (PP) | Maximum PP for the move | `.pp(GROWL, 2)` |
| PP Ups | 0 | `.pp_ups(GROWL, 2)` |
| Experience points (XP) | Minimum XP for the level | `.xp_to_next(1)` |
| Status | Healthy | `.status(Status::Burn)` |
| Held item | No item | `.item(item::LEFTOVERS)` |
| Ability | First ability of the species | `.ability(ability::MAGIC_GUARD)` |
| Nature | Hardy | `.nature(nature::ADAMANT)` |
| Form | `form::PLAIN` | `.form(form::ALOLAN)` |
| Sex flag | Male | `.female(true)` |
| Happiness | 70 | `.happiness(160)` |
| Determinant values (DVs) | 15 for each stat | `.dvs([15, 0, 15, 15, 15, 15])` |
| Effort values (EVs) | 0 for each stat | `.evs([4, 252, 0, 252, 0, 0])` |

The order for DVs and EVs is HP, Attack, Defense, Speed, Special Attack, and Special Defense.
The limit is 252 EVs for one stat.
The default total limit is 510 EVs for one member.
The ability must be available for the species and form.

## Initial stat stages

Use `stage(side, stat, value)` to start at a specified stat stage.
Specify a value from −6 to +6.
Use each pair of side and stat once.
The game first applies entry effects.
The test software then sets only the specified stages before the first turn.

```rust
let mut b = Battle::builder(mon(MEW, [ZAP_CANNON]), mon(SNORLAX, [SPLASH]))
    .stage(Player, Accuracy, -3)
    .stage(Opponent, Evasion, 3)
    .start()?;
let t = b.roll_in(100, 16).turn(ZAP_CANNON, SPLASH)?;
assert_eq!(t.after_first.opponent.hp, t.before.opponent.hp);
```

The combined stage is −6.
For Zap Cannon, roll 15 hits and roll 16 misses.
Use an actual move to test the change in a stage or its message.
See the [stage tests](../tests/battles/stages.rs).

## Game options

Use `Battle::builder` to set an option before the game calculates the stats.
Use the same team in both tests of an option.
Change only the option for the second test.

| Option | Default | Effect of a change |
| --- | --- | --- |
| `.abilities(false)` | On | Abilities have no effect. |
| `.natures(false)` | On | A nature does not change the stats. |
| `.perfect_dvs(true)` | Off | The game uses 15 for each DV in the calculation. |
| `.move_split(false)` | On | The type of the move sets the physical or special category. |
| `.affection(true)` | Off | High friendship can help the player in battle. |
| `.effort(Effort::Classic)` | `Effort::Modern` | The game has no total EV limit. |
| `.effort(Effort::Off)` | `Effort::Modern` | EVs have no effect on stats. |
| `.experience(Experience::Fixed)` | `Experience::Off` | The level of the recipient has no effect on the XP award. |
| `.experience(Experience::Scaled)` | `Experience::Off` | The level of the recipient changes the XP award. |

For example, compare the Attack stat with and without the effect of the Adamant nature.

```rust
for (enabled, expected) in [(true, 132), (false, 120)] {
    let b = Battle::builder(
        mon(MEW, [TACKLE]).nature(nature::ADAMANT),
        mon(MAGIKARP, [SPLASH]),
    )
    .natures(enabled)
    .start()?;
    assert_eq!(b.player().attack, expected);
}
```

See the [nature tests](../tests/battles/natures.rs) and the [option tests](../tests/battles/rules).

## Battle formats

Use `.format(BattleFormat::Inverse)` for an inverse battle.
For example, Tackle can hit a Ghost type in this battle.
The default is `BattleFormat::Standard`.

```rust
let mut b = Battle::builder(mon(EEVEE, [TACKLE]), mon(GASTLY, [SPLASH]))
    .format(BattleFormat::Inverse)
    .start()?;
b.turn(TACKLE, SPLASH)?;
assert!(b.opponent().hp < b.opponent().max_hp);
```

Use `.format(BattleFormat::Tower)` for a Battle Tower trainer.
The Tower uses the Set style.
The test supplies the two teams.
It does not test admission to the Tower or the selection of a trainer.
The [Tower tests](../tests/battles/rules/tower.rs) compare the same conditions in a standard battle.

## Link battles

Use `LinkBattle` to give a local action to each of two games.
The first game supplies the clock.
The second game receives the clock.
The games exchange teams, random values and actions through their serial ports.
See the [transfer and result rules](mechanics.md#link-battles).

### Select a console

Use `Player` for the first console and `Opponent` for the second console.
The `player` field in each view always gives the local member.
The `opponent` field gives the other member.

| Expression | Member |
| --- | --- |
| `turn.view(Player).after.player` | First team on the first console |
| `turn.view(Opponent).after.opponent` | Copy of the first team on the second console |
| `turn.view(Opponent).after.player` | Second team on the second console |
| `turn.view(Player).after.opponent` | Copy of the second team on the first console |

Use `b.state(console)` to read the last battle state.
Use `b.party(console, team, slot)?` for a party record.
For example, `b.party(Opponent, Player, 2)?` reads slot 2 of the second trainer's local party.
Use `b.emulator(console)` to read the game memory on that console.

### Select actions

Use a move, `switch(slot)`, `Continue` or `Forfeit` for each action.
The first argument of `turn` is the action on the first console.
Use `Continue` for a move that must continue, for example, on the second turn of Dig.
Use `STRUGGLE` if all the moves have zero PP.
The link battle tests do not accept `Auto` or an item from the Bag.
Use `b.check_action(console, action)` to check a choice on a copy.

Use `b.replace(Opponent, 3)` before the turn to select slot 3 on the second console after a knockout.
The same procedure applies to U-turn.
You can give more than one choice.
The default is the first member that can enter the battle.
An unused choice is an error.

### Check the transfer

```rust
let mut b = LinkBattle::builder(mon(RAICHU, [TACKLE]), mon(SNORLAX, [SPLASH]))
    .trainer_ids(10, 20)
    .random([0, 8, 15, 65, 23, 51, 99, 9, 199, 252])
    .start()?;
let turn = b.turn(TACKLE, SPLASH)?;
assert_eq!(turn.view(Opponent).exchanges[0].received, LinkAction::Move(1));
turn.assert_synced();
```

The game sends the slot number of a move.
The slot numbers in `LinkAction` start at 1.
Use `turn.view(console).exchanges` to read all the actions on that console.
A replacement can cause another exchange in the same turn.
Use `b.opening_bytes()` for the initial transfer and `turn.bytes` for the turn.
Each `LinkByte` gives both bytes.
An `opponent` value of `None` means that the second console was not ready.

The view also gives the first side to act, the hits, the messages and the random values.
Use `turn.assert_synced()` to compare the active members, field, exchanges, results and random values.
Use separate assertions for text.
For example, the word `Foe` identifies the other team's member.
Use `b.transcript(console)` for all messages on one console.

### Control the random values

Use `.seed(value)` to select the initial seed of the first game.
The second game starts with a different seed.
Both games must use the sequence from the first game.
Use `.random([..])` to give ten initial bytes to the first game before the transfer.
Each byte must be in the range 0 to 252.
The cable protocol reserves the last three values.
Entry effects can use values before the first move.
Use `turn.view(console).rolls` to read the values that the game used in the turn.
Use `b.random(console)?` for the ten bytes and the next position.
Use `.frame_budget(n)` to set the limit for each phase on each console.
The default is 1800 frames.

### Check the final result

```rust
let mut b = LinkBattle::new(mon(RAICHU, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
let turn = b.turn(TACKLE, Forfeit)?;
assert_eq!(turn.view(Player).after.outcome, Outcome::Won);
b.finish()?;
assert_eq!(b.score(Player)?.wins, 1);
assert_eq!(b.score(Opponent)?.losses, 1);
```

Check `Outcome::Won`, `Outcome::Lost` or `Outcome::Draw` before `finish`.
Use `finish` once after the last turn.
It runs the result screen and restores the original party.
Read `b.party(console, Player, slot)?` to check the restored member.
Use `b.score(console)?` for the total.
Use `b.record(console)?` for the other trainer's ID and the result against that trainer.
Each test starts with empty records in memory.

Keep `b` in scope for all assertions.
If a check fails, open both reports.
Look for `Player console` and `Opponent console` in `failure.txt`.
After `finish`, compare `link-result.png` and `link-record.png` in both directories.
The game clears the screen when it closes the records.

## Link trades

Use `LinkTrade` for a trade between two trainers.
Each emulator runs the game in the Trade Center.
The game sends the parties and the selections through the cable.
Each emulator has a separate save in memory. No game save file is necessary.
See the [trade rules](mechanics.md#link-trades) and the [tests](../tests/battles/link/trade.rs).

### Select the parties

```rust
use pc_test_suite::prelude::*;

#[test]
fn the_first_trainer_receives_the_second_offer() -> Result<()> {
    let mut game = LinkTrade::builder(
        mon(EEVEE, [TACKLE]),
        [mon(ABRA, [TELEPORT]), mon(PIKACHU, [THUNDERBOLT]).nickname("Spark")],
    )
    .trainer_ids(0xfe01, 0x02fe)
    .start()?;
    game.trade(1, 2)?.assert_synced();
    let received = game.saved(Player, 1)?;
    assert_eq!(received.nickname, "Spark");
    assert_eq!(received.trainer_id, 0x02fe);
    Ok(())
}
```

Use `LinkTrade::new(first, second)?` for the default IDs and seed.
Give each trainer one to six members. Each trainer must have a member that can battle.
An Egg or a fainted member can be in the first slot.
A nickname can have 1 to 10 characters.
Use letters A to Z, letters a to z, digits, spaces, `-`, `.`, `!`, or `?`.
Do not give a nickname to an Egg.

The first slot number is 1. In `game.trade(1, 2)?`, the first trainer offers slot 1. The other trainer offers slot 2.
The game removes the selected member. It puts the received member at the end of the party.
For a second trade, use the new slot numbers.

### Read the correct party

In `game.party(console, team, slot)?`, the first argument selects the console.
The second argument selects the local party (`Player`) or the copy from the cable (`Opponent`).
For example, `game.party(Opponent, Player, 1)?` reads the second trainer's local member in slot 1.
Compare this member with `game.party(Player, Opponent, 1)?` on the first console.

| Operation | Result |
| --- | --- |
| `game.count(console, team)?` | Number of members in the selected party. |
| `game.summary(console, team, slot)?` | Member on the summary screen. The game closes the screen before the next action. |
| `game.next_summary(console, team, slot)?` | Member on the screen after one press of Down. At the last slot, the same member must stay on the screen. |
| `game.saved(console, slot)?` | Local member from the main save. |
| `game.backup(console, slot)?` | Local member from the backup save. |
| `game.registration(console, species, form)?` | Pokédex flags on the selected console. |

The test software loads each save on a copy of the emulator.
The two live games stay at the party menus.
Use `.seed(value)` on the builder to repeat the initial random state.
The default limit for one trade action is 5400 frames. Use `.frame_budget(value)` to change the limit.

### Cancel an offer

```rust
use pc_test_suite::prelude::*;
use TradeDecision::{Accept, Cancel};

#[test]
fn one_cancellation_keeps_the_first_save() -> Result<()> {
    let mut game = LinkTrade::new(mon(EEVEE, [TACKLE]), mon(PIKACHU, [THUNDERBOLT]))?;
    let result = game.offer(1, 1, Accept, Cancel)?;
    result.assert_synced();
    assert!(!result.completed());
    game.messages(Player).assert_has("Too bad! The trade was canceled!");
    assert_eq!(game.saved(Player, 1)?.species, EEVEE);
    Ok(())
}
```

Use `trade` when you expect both games to save.
Use `offer` to check a refusal or a cancellation.
Use `TradeDecision::Back` for the B button and `TradeDecision::Cancel` for the Cancel row.
A game can refuse an offer before the question. Check `result.view(Player).refused` on the affected console.
Use `game.withdraw(1, 1)?` to press B on both consoles before the games send slot numbers.

`result.assert_synced()` compares the signals and the save flags.
It does not compare the parties. Add an assertion for the member under test.
See `result.view(console).exchanges` for the sent and received signals.
Use `game.opening_bytes()` for the initial transfer and `result.bytes` for the selected action.
Use `game.messages(console)` for the last action. Use `game.transcript(console)` for the full session.

After a trade or a cancellation, you can make another offer.
Use `game.request_exit(Player, 1)?` when only the first trainer wants to leave. The partner offers slot 1.
Use `game.finish()?.assert_synced()` when both trainers want to leave.
Keep `game` in scope until the last assertion. A failure gives a [report for each console](../README.md#examine-a-failure).

### Check the Cable Club

Use `CableClub::check` to check admission before the trainers enter a room.
This operation is separate from `LinkTrade::new` and `LinkBattle::new`.
The [entry tests](../tests/battles/link/club.rs) check both consoles.

```rust
use pc_test_suite::prelude::*;

#[test]
fn mail_stops_a_trade_before_the_first_byte() -> Result<()> {
    let first = LinkRequest::new(LinkRoom::TradeCenter)
        .party(mon(EEVEE, [TACKLE]).item(item::FLOWER_MAIL));
    let club = CableClub::check(first, LinkRoom::TradeCenter)?;
    assert_eq!(club.status(Player), LinkStatus::Mail);
    assert_eq!(club.status(Opponent), LinkStatus::Waiting);
    assert!(club.bytes.is_empty());
    Ok(())
}
```

For the control, use `item::LEFTOVERS`. Both games must give `LinkStatus::Ready`.
Use `LinkRoom::Colosseum` for a link battle.
Use `LinkRequest::new(room).abilities(false)` to change the ability setting on one console.
After a successful check, use `club.accepts_protocol(Player, 6, 5)?` to check the version rule on a copy.
This supplies version 6 and minimum version 5 to the game routine. The partner still runs the original build.

### Trade between the standard and Faithful builds

Build both editions from the same revision.
Set `PC_ROM` and `PC_SYM` for the standard build.
Give the [example](../examples/link_editions.rs) the path to the Faithful build.

```sh
cargo run --release --locked --example link_editions -- /path/to/faithful.gbc
```

If the symbol file has a different name, add its path after the game file.
The example uses each console as the clock source.
It checks that the same edition can enter the Colosseum and that different editions cannot enter together.
It then completes the trade between editions and checks the main and backup saves on both consoles.
The usual tests need only one game build.

Use `CableClub::with_roms(first, second, [a, b])` to check entry with two builds.
Use `LinkTrade::builder(first_party, second_party).roms(a, b).start()?` for the trade.
Here `a` and `b` are `Arc<Rom>` values. Each build needs its own symbol file.

## Map and weather

Use `.map(map::ROUTE_33)` to set the battle location.
The game reads the environment from the map.
It does not load the map graphics or run the map scripts.
Use `.weekday(Weekday::Monday)` to change the day from Sunday.
The time of day and the weekday are separate options.

```rust
for (day, expected) in [(Weekday::Sunday, Weather::Rain), (Weekday::Monday, Weather::Clear)] {
    let b = Battle::builder(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH]))
        .map(map::ROUTE_33)
        .weekday(day)
        .start()?;
    assert_eq!(b.state().weather, expected);
}
```

Use `.forecast(Forecast::Rain)` to add the selected map to the daily weather report.
The other values are `Forecast::Overcast` and `Forecast::Thunderstorm`.
The game checks the location and the report before it sets the battle weather.
For example, a rain report has no effect inside a cave.
See the [weather tests](../tests/battles/rules/weather.rs) for local weather and changes during a battle.

## Opponent decisions

Specify a move or a switch for a fixed opponent action.
Use `Auto` to let the game select the action.
This option applies to one turn.
Use `b.trainer_items()?` to check the two item slots of a trainer.

```rust
let mut b = Battle::builder(
    mon(MEW, [SPLASH]),
    mon(EEVEE, [DRAGON_RAGE]).hp(1),
)
.trainer(trainer::FALKNER)
.start()?;

let t = b.turn(SPLASH, Auto)?;
assert_eq!(t.opponent_action, Some(use_item(item::SUPER_POTION).into()));
assert_eq!(b.trainer_items()?, [item::NO_ITEM; 2]);
```

The default trainer class is `trainer::YOUNGSTER`.
The class sets the trainer items, decision rules, and prize rate.
The test specifies the team.
The [trainer tests](../tests/battles/ai.rs) also check move restrictions, status conditions, and switches.

Use `ai_move_rolls` to control the final choice between available moves.
The game uses the low two bits of the byte to select a candidate.
A rejected candidate requires another roll.
Use `ai_switch_rolls` for a voluntary trainer switch.
These controls apply only to `Auto`.
An unused value causes an error.

```rust
let mut b = Battle::wild(mon(MEW, [SPLASH]), mon(EEVEE, [TACKLE, LEER]))?;
let t = b.ai_move_rolls([3, 1]).turn(SPLASH, Auto)?;
assert_eq!(t.opponent_action, Some(LEER.into()));
```

The first roll selects an empty slot.
The second roll selects Leer.

## Switch offers

Use `.style(BattleStyle::Switch)` or `.style(BattleStyle::Predict)` before `.start()`.
The default is `BattleStyle::Set`.
Only Switch gives the name of the next opponent in the prompt.
The [style tests](../tests/battles/switches/style.rs) show each option.

```rust
let mut b = Battle::builder(
    [mon(MEW, [QUICK_ATTACK]), mon(EEVEE, [TACKLE])],
    [mon(MAGIKARP, [SPLASH]).hp(1), mon(SNORLAX, [SPLASH])],
)
.style(BattleStyle::Predict)
.start()?;
b.switch_on_offer(2).turn(QUICK_ATTACK, SPLASH)?;
assert_eq!(b.player().slot, 2);
```

Use `b.decline_switch()` to require a prompt and answer No.
If you omit the choice, the test software answers No to a switch offer.
Use `send_in` for a required replacement.

### Select a replacement before turn 1

Intimidate can activate an Eject Pack before the first turn.
Use `send_in` on the builder to select the replacement.
The game must request this replacement before turn 1.
If you omit this selection, the first available reserve enters the battle.

```rust
let team = [
    mon(TENTACOOL, [SPLASH]).ability(ability::LIQUID_OOZE).item(item::EJECT_PACK),
    mon(MAGIKARP, [SPLASH]),
    mon(EEVEE, [SPLASH]),
];
let foe = mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE);
let mut b = Battle::builder(team, foe).send_in(Player, 3).start()?;
assert_eq!(b.player().slot, 3);
assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
b.messages().assert_contains("Eject Pack activated!");
assert_eq!(b.turn(SPLASH, SPLASH)?.number, 1);
```

For a replacement during a turn, use `send_in` on the battle.
Use `party` to check the previous member.
Use `slot` to identify the new member if both have the same species.

```rust
let mut b = Battle::new(
    [mon(MEW, [FOCUS_ENERGY, BATON_PASS]), mon(MEW, [SPLASH])],
    mon(SNORLAX, [SPLASH]),
)?;
b.turn(FOCUS_ENERGY, SPLASH)?;
let t = b.send_in(Player, 2).turn(BATON_PASS, SPLASH)?;
assert_eq!(t.before.player.slot, 1);
assert_eq!(t.after.player.slot, 2);
assert!(t.after.player.focused());
```

### Check temporary effects

| Method or field | Result |
| --- | --- |
| `cursed()`, `seeded()` | Curse from a Ghost type or Leech Seed affects the member. |
| `destiny_bond()` | Destiny Bond is active on this member. |
| `confused()`, `confusion_turns` | The flag and the count for confusion. The count is 0 after confusion ends. |
| `minimized()`, `identified()` | The effects of Minimize and Foresight. Check Evasion separately with `stage(Evasion)`. |
| `unburdened()`, `flash_fire_active()` | The boost from Unburden or Flash Fire is active. |
| `mean_look()` | This member used Mean Look to prevent the other member from leaving. |
| `wrap_turns` | The number of remaining checks for Wrap, Fire Spin, or Whirlpool. The last check releases the member without damage. |

Use `after_first` to check an effect before the other side moves.
The next example checks Destiny Bond before Tackle.
It also checks the result of the knockout.

```rust
let mut b = Battle::new(
    mon(JOLTEON, [DESTINY_BOND]).hp(1),
    mon(SNORLAX, [TACKLE]),
)?;
let t = b.turn(DESTINY_BOND, TACKLE)?;
assert_eq!(t.first, Player);
assert!(t.after_first.player.destiny_bond());
t.messages.assert_contains("down with it!");
assert!(t.after.opponent.fainted());
```

The `ability` field gives the stored value.
If a member with Neutralizing Gas faints, this field gives `ability::NO_ABILITY`.
Use `before` to check the original value for that turn.

Use `check_action` on the target to check the result of a trap.
An ability, a held item, or the Ghost type can permit a switch.

```rust
let player = [
    mon(EEVEE, [SPLASH]).ability(ability::ADAPTABILITY),
    mon(MAGIKARP, [SPLASH]),
];
let mut b = Battle::new(player, mon(GASTLY, [MEAN_LOOK]))?;
b.check_action(Player, switch(2))?;
b.turn(SPLASH, MEAN_LOOK)?;
assert!(b.opponent().mean_look());
let error = b.check_action(Player, switch(2)).unwrap_err();
assert!(error.to_string().contains("trapped"));
```

## A test for each side

Use `both_sides!` when the two teams can exchange roles.
Import `crate::support::sides::{battle, both_sides, builder, play}` in the battle test module.
Use `use super::*;` in a child module.
Put the side under test first in the list of parameters for your function.

- Use `battle(side, user, target)` to start a battle.
- Use `builder(side, user, target)` to set options before the battle.
- Use `play(&mut b, side, action, other)` to give the first action to the specified side.
- Read the result with `t.after.active(side)`.

The [sleep tests](../tests/battles/status/sleep.rs) include `both_sides!(rest_blocks_two_turns, rest(RUN_AWAY, 2));`.
The macro calls `rest(Player, RUN_AWAY, 2)` and `rest(Opponent, RUN_AWAY, 2)` in separate tests.
Each test has a separate battle and separate failure files.
Use `cargo battle status::sleep::rest_blocks_two_turns` to run both tests.
Add `::opponent` to select only the opponent test.

For a [known difference](../CONTRIBUTING.md#examine-a-difference), use the last parameter to select the separate test.

| Parameter | Tests that run with `cargo regressions` |
| --- | --- |
| `ignore_player = "reason"` | Only the player test. |
| `ignore_opponent = "reason"` | Only the opponent test. |
| `ignore_both = "reason"` | Both tests. |

Write the cause of the difference in place of `reason`.
Give each failed test its own row in the [report](regressions.md).
If both sides pass, remove the parameter.
See the [link entry tests](../tests/battles/link/entry.rs) for an example with one failure and one pass.

Use a separate example and a control for each rule.
An exchange of roles does not replace the control.
Use `#[test]` in each ability, move, held item, and Bag item module.
The four indexes use these attributes to count tests.

## Ability tests

Use [one module for each ability](abilities.md).
Keep a common team in a local function.
Give each result and each control a separate test.
Use the result as the function name.
Rust adds the module names to the test name.

For example, `cargo battle abilities::chlorophyll::` selects all the tests for Chlorophyll.
The [module](../tests/battles/abilities/chlorophyll.rs) checks clear weather and sun at four times of day.
The other tests check rain, a different ability, the action order, and the end of the sun.

Use `Battle::builder(player, opponent).time_of_day(TimeOfDay::Night).start()?` for a battle at night.
Use `b.effective_speed(Player)?` to get the Speed after all changes.
The game calculates this value in a copy of the emulator.
The value `b.player().speed` gives the member stat.

For a damage comparison, refer to [Huge Power](../tests/battles/abilities/huge_power.rs).
The [helper](../tests/battles/support.rs) changes one ability between two battles.
Both attacks use the same damage and critical hit values.
The helper rejects a miss or a knockout.
It compares the HP loss before the effects at the end of the turn.

## Move tests

Use [one module for each move](moves.md).
For example, `cargo battle moves::tackle::` selects only the Tackle tests.
Use `cargo battle 'moves::r#return::'` for Return.
Rust uses the `r#` prefix for a name that is also a Rust keyword.

Use `choose_move` when a move opens a second menu.
For example, [Conversion](../tests/battles/moves/conversion.rs) lets the player select a type from another move.

```rust
let player = mon(PORYGON, [CONVERSION, WATER_GUN, TACKLE]).ability(ability::ANALYTIC);
let mut b = Battle::new(player, mon(SNORLAX, [SPLASH]))?;
b.choose_move(WATER_GUN).turn(CONVERSION, SPLASH)?;
assert_eq!(b.player().types, [types::WATER; 2]);
```

If the game rejects the first selection, specify a second selection.
For example, use `b.choose_move(TACKLE).choose_move(WATER_GUN).turn(CONVERSION, SPLASH)?;` for a new battle with the same teams.
If a selection is necessary, specify it exactly once for each menu.
An unused selection causes a test error.

For a forced attack, use `Continue` on each subsequent turn.
Use `b.check_action(Player, Continue)?;` to check for a forced attack without a new turn.
Refer to the [Outrage tests](../tests/battles/moves/outrage.rs).

## Wild battles

Use `Battle::wild(player, opponent)?` for one wild opponent.
For other options, use `Battle::builder(player, opponent).wild()` before `start()`.
The test supplies the wild member, its item, and its moves.
The game loads the member and calculates escape and combat results.
The test does not select a random encounter on a map.
If you use `WildLocation::Cave` with a map, select a cave map.
The game uses one battle type field for fishing and inverse battles.
You cannot select both types for one battle.

```rust
let player = mon(SNORLAX, [SPLASH]).item(item::SMOKE_BALL);
let mut b = Battle::wild(player, mon(JOLTEON, [TACKLE]))?;
let t = b.turn(Run, TACKLE)?;
assert_eq!(t.after.outcome, Outcome::Escaped);
```

The `Run` action is available to the player in a wild battle.
A successful attempt ends the battle before the opponent can attack.
A failed Speed check gives the opponent an action.
Use `b.expect_run_refusal().turn(SPLASH, TACKLE)?;` if a trap must prevent escape.
The game must permit a new choice in the same turn.
Refer to [the wild battle tests](../tests/battles/wild.rs).

### A knockout in a wild battle

The game can ask `Use next Pokémon?` after a knockout.
The default answer is Yes.
The first available member replaces the fainted member.
Use `use_next(3)` to require the question and select slot 3.
Use `escape_on_faint()` to answer No.
If escape fails, `send_in(Player, 2)` selects slot 2.

```rust
let team = [mon(SNORLAX, [SPLASH]).hp(40), mon(EEVEE, [SPLASH])];
let mut b = Battle::wild(team, mon(JOLTEON, [DRAGON_RAGE]))?;
let t = b.escape_on_faint().escape_roll(44).turn(SPLASH, DRAGON_RAGE)?;
t.messages.assert_order(&["Use next Pokémon?", "Can't escape!", "Go! Eevee!"]);
assert_eq!(t.after.player.slot, 2);
assert_eq!(t.escape_checks[0].limit, 43);
```

Use `escape_roll(value)` to set the next random byte for an escape check.
An earlier accuracy check cannot use this byte.
The limit includes the highest value that permits escape.
An unused byte causes an error.

Each entry in `t.escape_checks` gives the attempt number, the limit, and the roll.
A guaranteed escape has no random check.
A failed attempt and a knockout can give two checks in one turn.
Refer to [the Speed tests](../tests/battles/wild/speed.rs).### Special encounters

Use `wild_kind` before `start` for a special encounter.
Use `WildKind::Trap` or `WildKind::Legendary` for a battle that prevents escape.
For an unidentified ghost, use `WildKind::Ghost` and select `Fight`.
The game skips the move menu in this battle.
Refer to the [ghost tests](../tests/battles/wild/ghost.rs).

Use `WildKind::Roaming` to check the escape decision and the saved record.
The test supplies the opponent and its initial HP.
The record has one byte for HP.
Use a maximum of 255 current HP.

```rust
let mut b = Battle::builder(
    mon(MEW, [DRAGON_RAGE]).level(60),
    mon(RAIKOU, [SPLASH]).level(40).hp(80),
)
.wild_kind(WildKind::Roaming)
.start()?;
let t = b.turn(DRAGON_RAGE, Auto)?;
assert_eq!(t.opponent_action, Some(Run));
assert_eq!(t.after.outcome, Outcome::Fled);
b.finish()?;
assert_eq!(b.roamer()?.unwrap().hp, 40);
```

A capture or knockout clears the record at battle exit.
The [roaming tests](../tests/battles/wild/roaming.rs) also check status and traps.
These tests exclude the search for the opponent on the map.

### Bug-Catching Contest

Select one player member and one target.
Use `contest(n)` with 1 to 20 Park Balls.
Use `ParkBall` for a throw.
The player can also select a move or Run.
The Bag is unavailable.

```rust
let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SCYTHER, [SPLASH]).level(14))
    .contest(2)
    .previous_entry(mon(CATERPIE, [TACKLE]).level(10))
    .start()?;
let t = b.keep_entry().shake_rolls([0; 4]).turn(ParkBall, SPLASH)?;
t.messages.assert_has("Switch Pokémon?");
b.finish()?;
assert_eq!(b.contest_entry()?.unwrap().species, CATERPIE);
```

Omit `previous_entry` for the first catch.
Use `replace_entry()` to accept a new entry or `keep_entry()` to retain the earlier entry.
Use `park_balls()?` to read the quantity after a throw.
The [contest tests](../tests/battles/contest.rs) stop before the judges select a winner.

### Safari Zone

Use `safari(n)?` to start a battle with 1 to 30 Safari Balls.
The player has no active member.
Select one `SafariAction` per turn.

```rust
let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SCYTHER, [SPLASH]).level(14))
    .safari(30)?;
let t = b.rolls([2, 255]).turn(SafariAction::Bait)?;
assert_eq!(t.after.eating, 2);
```

For `Bait` and `Rock`, the first roll sets the duration.
The game uses the three low bits and rejects values above 4.
It adds one turn and then subtracts the current turn.
The second roll checks for escape if the game needs that roll.

Use `shake_rolls` for `SafariAction::Ball`.
Use `SafariAction::Run` to leave.
Read `t.after.base_rate` for the rate before the ball and HP adjustments.
Read `t.catch_rate` for the adjusted rate.
Refer to the [Safari tests](../tests/battles/safari.rs).

## Battle results

Use `b.turn(Forfeit, TACKLE)?;` to confirm a trainer battle forfeit.
Use `b.decline_forfeit().turn(SPLASH, TACKLE)?;` to answer No and continue.
The [forfeit tests](../tests/battles/exit/forfeit.rs) check the prompt and both answers.

`Outcome::Escaped` means that the player left.
`Outcome::Fled` means that the wild opponent left.
`Outcome::OutOfBalls` means that a failed throw used the last Park Ball.

Use `b.finish()?;` once after a final result.
This call completes the battle.
It stops before the game loads a map or starts the blackout script.
Examine the final party with `b.party(Player, 1)?`.
The last turn keeps its original snapshots.

### Post-battle rewards

Use `roll_in(10, 0)` for a successful Pickup check.
Use `pickup_roll` to specify the next item roll from 0 to 99.
Rolls 0 and 1 select the rare table.
Use `rare_pickup_byte` for the additional byte on that table.

```rust
let user = mon(TEDDIURSA, [QUICK_ATTACK]).level(50).ability(ability::PICKUP);
let mut b = Battle::new(user, mon(MAGIKARP, [SPLASH]).hp(1))?;
b.turn(QUICK_ATTACK, SPLASH)?;
b.roll_in(10, 0).pickup_roll(1).rare_pickup_byte(128).finish()?;
assert_eq!(b.reward_checks()[0].offered, Some(item::LUCKY_EGG));
assert_eq!(b.party(Player, 1)?.item, item::LUCKY_EGG);
```

Use `roll_in(20, value)` for Honey Gather.
Set each value after the last turn and before `finish`.
The game checks the last party slot first.
Supply one item roll for each successful Pickup check.
An unused value causes an error.
If you omit a value, the game makes the random choice.

Read `b.reward_checks()` after `finish`.
Each record gives the party slot, ability, range limit, and roll.
The record also gives the applicable item roll and rare byte.
The `offered` field gives the item before the game checks for space.
Use `b.quantity(item)` and `b.party(Player, slot)` to check receipt.

## Held items

Use `mon(EEVEE, [TACKLE]).item(item::LEFTOVERS)` to give a member an item.
Use `b.player().item` to check the item in the active record.
Use `b.party(Player, 1)?.item` to check the item in the party record.
After a victory, use `b.finish()?;` before the final item check.
The [held item tests](items.md) include effects, item use, and items that stay with the holder.

For a damage comparison, use [the same two teams](../tests/battles/items/assault_vest.rs).
Change only the item.
If the item prevents a move, select a valid action for both battles.
For example, use `DRAGON_RAGE` for a target with Assault Vest.
The item prevents the use of `SPLASH`.

## Items from the Bag

Use `bag` to add the items and quantities before the battle.
Each quantity must be from 1 to 99.
The game puts each item in its pocket.
Use `use_item` to select an item from the Bag.
The default target is the active member.

```rust
let mut b = Battle::builder(
    [mon(MEW, [SPLASH]), mon(EEVEE, [TACKLE]).hp(10)],
    mon(SNORLAX, [SPLASH]),
)
.bag([(item::POTION, 2)])
.start()?;
b.turn(use_item(item::POTION).on(2), SPLASH)?;
assert_eq!(b.party(Player, 2)?.hp, 30);
assert_eq!(b.quantity(item::POTION)?, 1);
```

Use `b.choose_move(TACKLE)` before an Ether if the target knows Tackle.
The game must request each move selection.
Use `b.check_action` to check the item, the quantity, and the party slot.
The game checks the effect on the target when you try the item.

For a refusal, give the item selection before the usual action.
The game must keep the item and permit another selection in the same turn.

```rust
let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
    .bag([(item::POTION, 1)])
    .start()?;
b.expect_refusal(use_item(item::POTION)).turn(SPLASH, SPLASH)?;
assert_eq!(b.quantity(item::POTION)?, 1);
```

Refer to the [Bag item index](bag.md) and the [inventory tests](../tests/battles/inventory.rs).

### Capture of a wild member

Use `wild_at` to select the conditions for a wild battle.
The choices are `WildLocation::Land`, `WildLocation::Cave`, `WildLocation::Fishing`, and `WildLocation::Surf`.
Use `caught_before` to give the player a Pokédex entry for the wild opponent.
The game does not ask for a nickname.

```rust
let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
    .wild()
    .bag([(item::POKE_BALL, 1)])
    .start()?;
let t = b.shake_rolls([0; 4]).turn(use_item(item::POKE_BALL), SPLASH)?;
assert_eq!(t.catch_rate, Some(15));
assert_eq!(t.after.outcome, Outcome::Caught);
assert_eq!(b.party(Player, 2)?.species, EEVEE);
```

Use `shake_rolls([255])` for a failure on the first shake.
Use no shake rolls for a guaranteed capture.
The game uses separate random values for critical captures and for battle moves.
An unused value causes an error.

### Critical captures

Use `.caught_species([EEVEE, PIKACHU])` to register the plain form of each species before the battle.
Use `.catch_charm()` to give the player the Catch Charm.
Use `b.critical_capture_roll(0)` to specify the roll for the critical capture check.
The game calculates the limit.
A roll below the limit gives a critical capture.

```rust
let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))
    .wild()
    .caught_species(Species::ALL[..31].iter().copied())
    .bag([(item::POKE_BALL, 1)])
    .start()?;
let t = b.critical_capture_roll(6)
    .shake_rolls([207])
    .turn(use_item(item::POKE_BALL), SPLASH)?;
let capture = t.capture.expect("ball throw");
assert!(capture.critical);
assert_eq!(capture.shake_rolls, [207]);
assert_eq!(t.after.outcome, Outcome::Caught);
```

The `capture` field is `None` if the game prevents the throw.
It includes the critical capture roll, the shake rolls, and their limits for each throw.
The trace includes the values from the game and the values from the test.
See [the replay test](../tests/battles/capture/shakes.rs).

### The party, PC boxes, and the Pokédex

For a full party, use `b.boxed(1, 1)?` to read the first slot of Box 1.
Box numbers and slot numbers start at 1.
An empty slot gives `None`.
The test software uses a separate copy of the emulator for this check.

```rust
let mut b = Battle::builder(vec![mon(MEW, [SPLASH]); 6], mon(EEVEE, [SPLASH]))
    .wild()
    .bag([(item::MASTER_BALL, 1)])
    .start()?;
assert!(!b.pokedex(EEVEE)?.caught);
let t = b.turn(use_item(item::MASTER_BALL), SPLASH)?;
t.messages.assert_has("Eevee was sent to Box 1.");
b.finish()?;
assert!(b.pokedex(EEVEE)?.caught);
assert_eq!(b.boxed(1, 1)?.expect("Box 1").species, EEVEE);
```

Use `b.pokedex(EEVEE)?.seen` for the seen flag.
For a regional form, use `b.pokedex_form(VULPIX, form::ALOLAN)?.caught`.
See [the PC tests](../tests/battles/capture/storage.rs) and [the Pokédex tests](../tests/battles/capture/pokedex.rs).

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

### Fight menu

Use `b.fight_menu(Player)?` or `b.fight_menu(Opponent)?` before a turn.
The test software calls the game routines on a copy of the emulator.
The live battle and the next random values stay the same.

```rust
let mut b = Battle::new(
    mon(EEVEE, [GROWL, TACKLE]).item(item::ASSAULT_VEST).pp(TACKLE, 1),
    mon(SNORLAX, [SPLASH]),
)?;
let menu = b.fight_menu(Player)?;
assert_eq!(menu.actions, [Action::Move(TACKLE)]);
assert_eq!(menu.blocked, [(GROWL, MoveRestriction::AssaultVest)]);
b.turn(TACKLE, SPLASH)?;
assert_eq!(b.fight_menu(Player)?.actions, [Action::Move(STRUGGLE)]);
```

`actions` gives the available moves in slot order.
`blocked` gives each unavailable move and the first cause from the game.
The causes are `NoPp`, `Disabled`, `ChoiceItem`, `AssaultVest`, `Encore`, and `GorillaTactics`.
If the game skips move selection, the list of causes is empty.
The required action can be `Continue` or `Fight`.

Use `b.check_action(Player, switch(2))?` to check a switch without a new turn.
For a prohibited move, use `b.check_action(Player, TACKLE).unwrap_err()`.
Check the cause in the error text.

### PP and move restrictions

Use `.pp_ups(move_name, count)` to set zero to three PP Ups.
Use `.pp(move_name, amount)` to set the available PP.
The order of these two calls has no effect.
Without `.pp`, each move starts with its maximum PP.

```rust
let mut b = Battle::new(
    mon(MEW, [TACKLE, SPLASH]).pp_ups(SPLASH, 3).pp(SPLASH, 2),
    mon(SNORLAX, [ENCORE, SPLASH]),
)?;
b.turn(SPLASH, ENCORE)?;
assert_eq!(b.player().encored_move, Some(SPLASH));
assert_eq!(b.player().encore_turns, 3);
b.turn(SPLASH, SPLASH)?;
assert_eq!(b.player().pp(SPLASH), 0);
assert_eq!(b.party(Player, 1)?.pp_ups(SPLASH), 3);
assert_eq!(b.player().encored_move, None);
b.check_action(Player, TACKLE)?;
```

Use `disabled_move` and `disable_turns` for Disable.
A Choice item alone gives `None` for `encored_move`.
Use `b.fight_menu(Player)?.blocked` to check for a Choice item restriction.

### Actions on later turns

Use `Continue` for a forced move or a recharge.
Repeat the move name for Encore or a Choice item.

| Method of `Active` | Information |
| --- | --- |
| `charging()`, `airborne()`, `underground()` | The first part of a two-turn move. |
| `recharging()` | The user must wait for one turn. |
| `rampaging()`, `rampage_turns()` | The state and number of forced attacks left for Thrash, Outrage, or Petal Dance. |
| `rolling_out()`, `rollout_hits()` | The state and number of hits in the current Rollout sequence. |
| `curled()` | Defense Curl can increase Rollout damage. |
| `raging()` | Rage can increase Attack after a hit. |
| `flinched()` | The flinch flag. Check it in `t.after_first`. |

```rust
let mut b = Battle::new(mon(EEVEE, [DIG, SPLASH]), mon(SNORLAX, [SPLASH]))?;
b.turn(DIG, SPLASH)?;
assert!(b.player().underground());
assert_eq!(b.fight_menu(Player)?.actions, [Continue]);
let t = b.turn(Continue, SPLASH)?;
assert_eq!(t.hits[0].movement, DIG);
assert!(!b.player().charging());
```

## Snapshots

Use `let t = b.turn(TACKLE, SPLASH)?;` to keep the result of a turn.
The snapshots stay the same after subsequent turns.

| Field | Information |
| --- | --- |
| `t.number` | The turn number. The first turn is 1. |
| `t.first` | The side that acts first. |
| `t.order` | The priority for each side and the final Speed tie roll. An early exit can give `None`. |
| `t.accuracy_checks` | The user, move, hit limit, and roll for each accuracy check. |
| `t.hits` | A record for each direct hit in order of impact. |
| `t.escape_checks` | The attempt number, limit, and roll for each random escape check. |
| `t.opponent_action` | The opponent decision before the first action. An early exit can give `None`. |
| `t.catch_rate` | The modified rate before the capture checks. If the game skips these checks, the value is `None`. |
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

### Direct damage

`Turn`, `State`, `Active`, and `Hit` are in the prelude.
Use `t.hits` to examine all strikes in order.
Use `t.hits_by(Player)` to select the strikes of the player.
`side.other()` gives the opposite side.
A miss, recoil, and poison damage have no entries.
A delayed attack has an entry on the turn of impact.

```rust
let mut b = Battle::new(
    mon(MEW, [DRAGON_RAGE]),
    mon(EEVEE, [SPLASH]).hp(100).item(item::ORAN_BERRY),
)?;
let t = b.turn(DRAGON_RAGE, SPLASH)?;
let hit = t.hits_by(Player).next().expect("Dragon Rage hit");
assert_eq!(hit.damage(), 40);
assert_eq!((hit.hp_before, hit.hp_after, hit.hp_after_items), (100, 60, 70));
assert_eq!(t.after.opponent.item, item::NO_ITEM);
```

| Field or method of `Hit` | Information |
| --- | --- |
| `user`, `movement` | The side and the move that caused the hit. |
| `move_type` | The type of the move when damage occurs. Use this field for Hidden Power. |
| `target`, `target_slot` | The side and the party slot at impact. The first slot is 1. |
| `critical` | The game marked this strike as a critical hit. |
| `hp_before`, `hp_after` | The HP of the target before and immediately after damage. |
| `hp_after_items` | The HP at the end of the damage routine. A Berry can increase this value. |
| `damage()` | The HP that the target lost before recovery. |
| `hit_substitute` | The substitute took the hit. |
| `substitute_before`, `substitute_after` | The HP of the substitute before and after the strike. |
| `substitute_damage()` | The HP that the substitute lost. |
| `survival` | The effect that prevented a knockout, or `None`. |

A failure report includes the HP before recovery if the target regained HP during the hit.
Compare `before-recovery.png` with `hit.png` for the first hit.
For later hits, compare the files with the same number.
For example, `before-recovery-02.png` and `hit-02.png` show the second hit.

Use `active.substitute_hp` to read the remaining HP of the substitute.
This value is 0 when there is no substitute.

### Protection and survival

Use `protected()` and `enduring()` after the first action.
The game clears these flags before the next turn.
Use `protection_count` to read the counter for consecutive uses of Protect and Endure.

```rust
let mut b = Battle::new(mon(EEVEE, [ENDURE]).hp(3), mon(MEW, [DRAGON_RAGE]))?;
let t = b.turn(ENDURE, DRAGON_RAGE)?;
assert!(t.after_first.player.enduring());
assert_eq!(t.hits[0].survival, Some(Survival::Endure));
assert_eq!(t.after.player.hp, 1);
assert!(!t.after.player.enduring());
assert_eq!(t.after.player.protection_count, 1);
```

`Survival` also has the values `Sturdy`, `FocusBand`, `FocusSash`, and `Affection`.
The game can prevent a knockout and then remove the last HP with poison.
Use `t.before_residual` to examine the state between these events.

## Experience and evolution

The default battle does not give XP.
The `evolution` option enables `Experience::Fixed` if the XP option is off.
It keeps `Experience::Scaled` if you selected this option.
With XP on, the default time for evolution is after battle.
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
The `finish` call also starts the abilities that operate after a victory.
Refer to the [Honey Gather tests](../tests/battles/abilities/honey_gather.rs).
The `finish` call does not change the snapshots of the last turn.
Use `b.experience(Player, 1)?` to get the XP of a party member.

### Cancel an evolution

The default action lets the member evolve.
Use `cancel_evolution` with the party slot of the member. The first slot is 1.
For evolution during battle, give the choice before the turn that causes the level increase.
The opponent must have a reserve.

```rust
let player = mon(ONIX, [QUICK_ATTACK])
    .level(30)
    .xp_to_next(1)
    .item(item::METAL_COAT);
let target = mon(MAGIKARP, [SPLASH]).level(5).hp(1);
let mut b = Battle::builder(player, [target.clone(), target])
    .evolution(Evolution::DuringBattle)
    .start()?;

b.cancel_evolution(1).turn(QUICK_ATTACK, SPLASH)?;
b.messages().assert_contains("Huh? Onix stopped evolving!");
assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
```

For evolution after victory, use `b.cancel_evolution(1).finish()?;` after the last knockout.
For two cancellations, give the two choices in the order of the animations.
Use `frame_budget(3600)` if two members evolve on one turn.
An unused choice causes an error.
The game reads B during the animation.
The report keeps the images for each evolution attempt until the end of the battle.
Check `before-evolution.png` for the start of the attempt.
If the player presses B, compare `evolution-choice.png` with `evolution-cancelled.png`.
The second image shows the confirmation on a copy of the display.
For an accepted evolution, check `evolution.png`.
A second image of the same kind has the suffix `-02`, for example `evolution-02.png`.
See the [image tests](../tests/battles/diagnostics/evolution_choice.rs).
See the [cancellation tests](../tests/battles/evolution/cancellation.rs) and the [rules for each method](mechanics.md#evolution-during-and-after-battle).
Use `.form(form::SPIKY_EARED)` to select Spiky-eared Pichu for a control.

### Rewards and effort values

Use the `evolution` option to enable experience points.
A member can get effort values when experience points are off.
The [training tests](../tests/battles/items/power_bracer.rs) use Magikarp for the basic yield of one Speed effort value.
The [prize tests](../tests/battles/items/amulet_coin.rs) compare wallet amounts before and after a victory.

| Expression | Result |
| --- | --- |
| `b.experience(Player, 1)?` | Total experience points of the first member |
| `b.happiness(Player, 1)?` | Friendship of the first member |
| `b.evs(Player, 1)?` | Effort values in the same order as `mon(...).evs(...)` |
| `b.money()?` | Wallet amount |
| `b.pay_day_money()?` | Coins from Pay Day before the end of the battle |

### New moves

The game puts a new move into the first empty slot.
If all four slots contain moves, specify the old move and the new move.

```rust
let player = mon(SQUIRTLE, [QUICK_ATTACK, LEER, TACKLE, SPLASH])
    .level(6)
    .xp_to_next(1);
let mut b = Battle::builder(player, mon(MAGIKARP, [SPLASH]).level(5).hp(1))
    .evolution(Evolution::AfterBattle)
    .start()?;
b.replace_move(TACKLE, WATER_GUN).turn(QUICK_ATTACK, SPLASH)?;
assert_eq!(b.party(Player, 1)?.moves[2], WATER_GUN);
```

Use `b.decline_move(WATER_GUN)` to keep the four moves.
For two prompts, specify both choices in order.
The game must offer the specified move.
Refer to the [level tests](../tests/battles/level/learn.rs).

## Message tests

The game puts the final names, numbers, and punctuation in the message box.
The test software reads these characters from `wTilemap`.
It puts a space between lines and keeps the case of the letters.
It keeps repeated messages in display order.
For an unknown character, the test software shows the hexadecimal tile number in angle brackets.

1. After `start`, use `b.messages()` to check the first messages.
2. For a turn, use the `messages` field of the turn.
3. After `b.finish()?;`, use `b.messages()` to check the victory and evolution messages.

```rust
use pc_test_suite::prelude::*;

#[test]
fn growl_follows_splash() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    let turn = b.turn(GROWL, SPLASH)?;
    turn.messages.assert_order(&["Foe Magikarp used Splash!", "Eevee used Growl!"]);
    Ok(())
}
```

| Check | Method |
| --- | --- |
| Exact message | `assert_has("Eevee used Growl!")` |
| Part of one message | `assert_contains("used Growl")` |
| No message with this text | `assert_absent("missed")` |
| Text in separate messages in the specified order | `assert_order(&["used Growl", "Attack fell"])` |
| Complete list of messages | `as_slice()` |

The `assert_order` method permits other messages between the specified messages.
For a Boolean result, use `has` or `contains`.
Each turn keeps its own messages when you start the next turn.
The `b.messages()` method gives only the list from the most recent operation.

Use `b.transcript()` to get the text for the complete battle.
The [failure files](../README.md#examine-a-failure) include this text in `messages.txt`.
The frame numbers show when the game prepared each page.
The display can show the page one or more frames later.
The images and the messages can have different numbers.

The text checks include the standard message box and the ability names.
For example, use `b.messages().assert_has("Gyarados's Intimidate");` after entry.
The tests read the two names when the game prepares the ability display.
The display does not include a prefix for the opponent.
The text checks exclude menus and HP bars.
Refer to the [battle messages](../tests/battles/messages.rs) and the [evolution messages](../tests/battles/evolution/messages.rs) for examples.

## Random values

The initial seed is `0x50435453`.
Use `Battle::builder(player, opponent).seed(42).start()?` to change the seed.
The game also reads the hardware divider.
For a repeat test, use the same game build, options, and actions.

The `rolls` method gives bytes to `BattleRandom` for one turn or for `finish`.
The game can reject a value and request another value.
After the last byte, the game supplies the next random values.
If a byte remains at the end of the operation, the test fails.

```rust
let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
b.rolls([90]).turn(THUNDER_WAVE, SPLASH)?;
assert_eq!(b.opponent().status, Status::Healthy);
```

Use `optional_rolls` for a direct call to `BattleRandom` that can be absent.
Required bytes have priority.
A range check cannot use an optional byte.
Read `t.optional_rolls` to check which bytes the game used.
The turn discards all unused optional bytes.

```rust
let user = mon(EEVEE, [SWORDS_DANCE]).status(Status::Paralysis);
let mut b = Battle::new(user, mon(MAGIKARP, [SPLASH]))?;
let t = b.optional_rolls([63, 64]).turn(SWORDS_DANCE, SPLASH)?;
assert_eq!(t.optional_rolls, [63]);
assert_eq!(t.after.player.stage(Attack), 0);
```

Use `roll_in(limit, value)` to select a value for the next `BattleRandomRange` call with that limit.
The range starts at 0 and excludes the limit.
For example, `roll_in(100, 90)` selects 90 in the range from 0 to 99.
A value outside the range or an unused value causes an error.

```rust
let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
b.roll_in(24, 23).roll_in(16, 15).turn(TACKLE, SPLASH)?;
b.messages().assert_absent("A critical hit!");
```

For equal limits, the game uses the values in the specified order.
A value for the specified limit has priority over a byte from `rolls`.
One limit can apply to different checks in a turn.
For example, accuracy and a secondary effect can both use 100.

Use `optional_roll_in(limit, value)` for a range check that the game can skip.
Required values have priority.
An accuracy check cannot use an optional range value.
Read `t.optional_ranges` for the limit and value of each optional range that the game used.
Unused optional values expire after the turn.

```rust
let mut b = Battle::new(mon(MEW, [HEADBUTT]), mon(SNORLAX, [SPLASH]))?;
let t = b.optional_roll_in(100, 29).turn(HEADBUTT, SPLASH)?;
assert_eq!(t.optional_ranges, [(100, 29)]);
t.messages.assert_contains("flinched!");
```

Refer to the [Thunder Wave tests](../tests/battles/moves/thunder_wave.rs) for the adjacent hit and miss values.

### Accuracy checks

Use `accuracy_roll(side, value)` for a hit check.
Specify the side that uses the move.
Give a value from 0 to 99.
This value has priority over `roll_in` and `rolls`.
A hit requires a roll below the limit.

```rust
let mut b = Battle::new(mon(MEW, [EMBER]), mon(SNORLAX, [SPLASH]))?;
let t = b.accuracy_roll(Player, 99).roll_in(100, 9).turn(EMBER, SPLASH)?;
assert_eq!(t.accuracy_checks, [AccuracyCheck {
    user: Player, movement: EMBER, limit: 100, roll: 99,
}]);
assert_eq!(t.after.opponent.status, Status::Burn);
```

The example uses roll 99 for the hit and roll 9 for the burn.
For the counterexample, use roll 10 for the burn.
The same hit then leaves the target healthy.

The game can skip the check.
For example, Swift and a move with No Guard can hit without a roll.
Protect can also stop a move before this check.
An unused value causes an error.

```rust
let mut b = Battle::new(mon(MEW, [SWIFT]), mon(SNORLAX, [SPLASH]))?;
let t = b.turn(SWIFT, SPLASH)?;
assert!(t.accuracy_checks.is_empty());
assert!(t.after.opponent.hp < t.before.opponent.hp);
```

Use `t.accuracy_checks` to read the values that the game supplied.
The list gives the results in the order of use.
For a repeat test, supply each roll to the same side.
Refer to the [examples for both sides](../tests/battles/accuracy/rolls.rs).

### Speed ties

Use `speed_tie_roll` to set the byte for a Speed tie in the move order routine.
The game can use the byte before it compares move priority.
A higher priority still takes precedence.
Other Speed checks for items and abilities cannot use this value.
At equal priority, an odd value selects the player in a normal battle.
An even value selects the opponent.
If the game does not need the value, the test fails.

```rust
let mut b = Battle::new(mon(EEVEE, [QUICK_ATTACK]), mon(EEVEE, [QUICK_ATTACK]))?;
let t = b.speed_tie_roll(1).turn(QUICK_ATTACK, QUICK_ATTACK)?;
let order = t.order.expect("the game must compare both moves");
assert_eq!(order.priority(Player), 1);
assert_eq!(order.priority(Opponent), 1);
assert_eq!(order.tie_roll, Some(1));
assert_eq!(t.first, Player);
```

If the game supplies the byte, `tie_roll` gives the actual value.
Use this value in a second test to repeat the decision.
The [tie tests](../tests/battles/order/ties.rs) also check Trick Room and Quick Claw.

## Limits

The link tests use a cable in the emulator. They do not check a physical cable or the walk to the room.
The Trade Center tests use button input at the party menus and the confirmation question.
The Cable Club tests start the game routines for the selected rooms.

For ordinary battles, the test software supplies the menu selections.
The tests select the item and the party slot without manual cursor movement.
They do not check the pocket display or map events.
The default game options include abilities, natures, and separate physical and special moves.
The test software sets automatic text advance and stops battle scene animations.
An error stops the battle. Start a new battle after an error.
