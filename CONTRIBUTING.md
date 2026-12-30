# Contribution procedure

## Add a test

1. Select one rule to check. Refer to the [battle rules](docs/mechanics.md).
2. Find a similar test in [tests/battles](tests/battles).
3. Give the test a name that describes the expected result.
4. Use the smallest team that permits the test.
5. If one member needs no effect, give it `SPLASH`.
6. Select different speeds unless the test needs equal speeds.
7. Specify one pair of actions for each turn.
8. Add an assertion for the expected result.
9. Make a separate control test. Change the condition for that result.
10. Start both tests. For example, use `cargo battle levitate`.
11. Temporarily change the expected result to an incorrect value.
12. Make sure that the assertion fails for the correct reason.
13. Restore the correct value.
14. Do the [checks before a commit](#checks-before-a-commit).

For a control, keep the teams and moves the same if possible.
For example, Koffing with Levitate takes no damage from Earthquake.
Koffing with Stench takes damage from the same move.
Refer to [Levitate](tests/battles/abilities/levitate.rs).

Use one file for each ability, move, held item, or Bag item.
Add the module to [abilities.rs](tests/battles/abilities.rs), [moves.rs](tests/battles/moves.rs), [items.rs](tests/battles/items.rs), or [bag.rs](tests/battles/bag.rs).
Use the lower case letters of the constant name for the file name.
Use `cargo coverage --write` to update the [ability](docs/abilities.md), [move](docs/moves.md), [held item](docs/items.md), and [Bag](docs/bag.md) indexes.
The same command updates the [source index](docs/sources.md).
Use `cargo coverage` to check the four tables and the source index.
The check counts test functions. Review the control for each result.

Rust selects all test names that contain the filter text.
For example, `ai::moves::` would also match `moves::`.
Use `ai::choices::` for the trainer decisions.
For a Rust keyword, use the full name, for example `cargo battle 'moves::r#return::'`.

The GitHub job compares the compiled names with all four tables and the list of separate tests.
Use these commands in Bash for the same check.

```sh
cargo battle -- --list > target/battles.list
cargo regressions --list > target/regressions.list
cargo coverage --compiled target/battles.list target/regressions.list
```

Use a limit test for a number.
For example, the two Thunder Wave tests use adjacent random values.
One value causes a hit. The other value causes a miss.

## Examine a difference

1. Read the failure trace.
2. Examine the display images for the turn.
3. Check the options, the teams, and the actions.
4. Compare the result with the game documentation.
5. If the game documentation has no rule, use the [source order](docs/mechanics.md#source-of-the-expected-result).
   Check for a matching cartridge test. Check the [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/) for the applicable generation.
   Add a link to the evidence in the [battle rules](docs/mechanics.md).
6. Examine the related game routine.
7. If the game has a defect, keep the correct expected result in the test.
8. Record the game revision and the test command in [the regression list](docs/regressions.md).
9. Give the observed result and the expected result.
10. For a known difference, use `#[ignore = "reason"]` and run `cargo regressions`.
11. Add one row for each failed check. Give the expected result and the actual result.
12. Give the [game commit](scripts/game-revision.txt) in each row.
13. Add `<!-- test module::test_name -->` after the commit link in the same cell.
14. Add `<!-- observed 15, expected 45 -->` with the actual values from the assertion after the test name.
15. For other failures, put the first error message after `observed`.
16. Put controls that pass in a separate table.
17. Add a paragraph that starts with `**Cause.**` for each group. Link to the applicable game routine at the tested revision.
18. If the cause is uncertain, use `**Likely cause.**`. Give the evidence and the check that can confirm it.
19. If you know a correction, give it under `**Possible correction.**`. Identify the exact revision for a comparison with a modified game.
20. If the expected rule depends on a design decision, add `**Rule to confirm.**` and give both results.
21. Use `bash scripts/report-regressions.sh` to compare the results with the report.

A memory address or a flag can show what the game did.
The expected result must come from a rule or from an independent control.
A change to an assertion must have a reason other than a failed test.

## Test software

An ordinary battle has one Game Boy Color emulator and cartridge.
A link battle or a trade uses two independent emulators and cartridges.
By default, the emulators use the same game bytes and symbols.
The [edition check](docs/tests.md#trade-between-the-standard-and-faithful-builds) uses separate builds.
The tests do not need a boot ROM, a save state, or a change to the game source.

| Module | Function |
| --- | --- |
| [rom](src/rom.rs) | The loader checks the game title, code, and move data against the symbol file. |
| [emulator](src/emulator.rs) | The emulator stops at breakpoints in specified banks. It can read RAM, call game routines, and save display images. |
| [capture](src/capture.rs) | This module records the critical capture and shake checks. It also reads PC boxes and the Pokédex. |
| [setup](src/setup.rs) | The game initializes the hardware. At `CrystalIntroSequence`, the test software prepares both teams. |
| [rules](src/rules.rs) | This module sets the initial game options for both teams. |
| [team](src/team.rs) | This module checks the data for each member before the battle. |
| [turn](src/turn.rs) | The test software starts a turn and records the results. |
| [actions](src/turn/actions.rs) | The game checks selections and offers switches. |
| [choices](src/turn/choices.rs) | This module keeps the choices and random values for one turn or the exit. |
| [AI](src/ai.rs) | This module reads the opponent decision after the game checks the items and switches. |
| [move menu](src/learn.rs) | The game can replace a move or keep all four moves. |
| [exit](src/turn/exit.rs) | This module continues to the map script after the battle. |
| [state](src/state.rs) | This module reads the party records, active members, and field data. |
| [battle](src/battle.rs) | The `Battle` type gives access to the actions, snapshots, and results. |
| [link](src/link.rs) | The [cable](src/link/cable.rs) transfers bytes. The [battle controls](src/link/runner.rs) supply the actions on both consoles. |
| [Cable Club](src/link/club.rs) | The two games check the room, protocol, game ID, and options before entry. |
| [Trade Center](src/link/trade.rs) | The [trade controls](src/link/trade/runner.rs) supply button input. The game moves the party records and writes both saves. |
| [messages](src/messages.rs) | This module reads the message text after the game inserts the names and the numbers. |
| [artifacts](src/artifacts.rs) | This module saves the display images and the trace after a failure. |

The game uses `GetBaseData`, `CalcExpAtLevel`, and `CalcPkmnStats` for each member.
The game calculates the trainer prize with `ComputeTrainerReward`.
For a wild opponent, `InitEnemy` uses the party record from the test.
The test software then starts `DoBattle`.
The game uses `CheckLockedIn`, `CheckUsableMove`, and `UserCanSwitch` to check the actions.

The usual stop point is `BattleTurn`, `WinTrainerBattle`, or `LostBattle`.
A wild victory stops at `ResolveFaints.won`.
After an escape or a capture, `DoBattle` returns.
For a win or a loss, `finish` continues until `DoBattle` returns.

The game then runs `ExitBattle`.
This routine restores items and checks for evolution if applicable.
The `Script_reloadmapafterbattle` routine selects the post-battle abilities or the blackout script.
The test stops before the map change or the blackout script.

For a [link battle](docs/tests.md#link-battles), the test starts at `Gen2ToGen2LinkComms` after the trainers enter the Colosseum.
The game sends both parties and starts the battle.
The two games stop at `BattleTurn` or `ExitBattle`.
The `finish` method runs each game to `ExitLinkCommunications`.
At that point, the game has saved the result and loaded the original party.

For [link trades](docs/tests.md#link-trades), start the two games at `LinkCommunications`.
Use `CableClub::check` for the separate entry tests at `PerformLinkChecks`.
The Trade Center uses `CheckPartyForMail` before the connection.
After the games exchange the parties, select a local slot on each console.
Use `offer` for a refusal or a cancellation. Use `trade` for a successful exchange.
The game runs `SaveAfterLinkTrade` and sends the new party to the other console.
Check the saved member and the copy on the other console.
For a control, cancel with one trainer and check that the original party did not change.
For a trade evolution, check the item after the save. Repeat the trade without the item.
For a direct trade evolution, use an Everstone for the control.
Use `finish` to check the exit at `ExitLinkCommunications`.

The default limit for a trade action is 5400 emulator frames.
The default limit for a turn is 1800 emulator frames.
For a longer turn, use `.frame_budget(3600)` before `.start()`.
The limit does not depend on computer speed.

For a test of one game routine, use `Emulator::new(Rom::configured()?)?`.
Use `run_to` to stop at a symbol after stack initialization.
Then use `call` to start the routine.
The [type tests](tests/battles/type_chart.rs) give an example.

## Change the game revision

The symbol file must agree with the game file.
The loader can find some incorrect combinations. It cannot check all symbols.
The game constants can also change between revisions.

1. Make the game build in a separate directory.
2. Set `PC_ROM` to the new game file.
3. If necessary, set `PC_SYM` to the new symbol file.
4. Check the game identifiers.

   ```sh
   cargo run --release --locked --features rom --bin sync_ids -- /path/to/polishedcrystal --check
   ```

5. If the identifiers changed, make a new list in a separate test checkout.

   ```sh
   cargo run --release --locked --features rom --bin sync_ids -- /path/to/polishedcrystal
   ```

6. Examine the changes with `git diff -- src/ids.rs`.
7. Check the memory layouts, the option bits, and the [battle routines](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm).
8. Start the tests with the new game file.

The generator reads the species, move, item, ability, nature, type, trainer class, and map constants.
The high byte of a map ID gives the map group.
The low byte gives the map number in that group.
It keeps the reserved slots.
It reads the held effect column in `data/items/attributes.asm` to select the held items.
The battle menu column gives the list of items for the Bag tests.
The list also includes Exp. Share.
The standard build uses `BRICK_BREAK` for slot 249.
Rust also accepts `ROCK_SMASH` for this slot.

### Check all battles in one run

Use these commands in Bash to test a new game revision.
Keep the previous revision file and report for the comparison.
Use a new directory for each run.

```sh
mkdir -p target
run=$(mktemp -d target/battles.XXXXXXXX)
PC_ARTIFACTS="$run/files" cargo battle -- --include-ignored > "$run/battles.log" 2>&1 || test "$?" -eq 101
cargo coverage --artifacts "$run/battles.log" "$run/files"
```

Cargo can return 101 when a test fails.
Read the log. Make sure that the run finished.
Examine each change in the [results](docs/regressions.md).
Update the report, the game commit, and the `ignore` settings.
Then check the saved log against the two lists of compiled tests.

```sh
cargo battle -- --list > "$run/all.list"
cargo regressions --list > "$run/separate.list"
cargo coverage --full "$run/battles.log" "$run/all.list" "$run/separate.list"
```

The last command checks every test name and the final counts.
Each ordinary test must pass. Each separate test must give the recorded failure.
The check rejects duplicate, missing, filtered, or ignored tests.
You can repeat this check without another battle after a change to the report or an `ignore` setting.
If you change a test condition, an assertion, the test software, or the game, run the tests again.

### Repeat the failed tests from one run

Use `cargo runs` to find the run number.
For example, `cargo failures 12 --summary` gives the number of failures in each module for run 12.
Use `cargo rerun 12` to repeat the exact tests that failed.
If you set `PC_ARTIFACTS` for the run, set it to the same parent directory for these commands.

You can also use the log from the full run above.

```sh
cargo failures --log "$run/battles.log" > "$run/failed.txt"
cargo rerun --file "$run/failed.txt"
```

Repeat the full run after the corrections. A check of the failed tests alone cannot find new failures in other tests.

### Check only the separate tests

Use these commands to compare all tests that have the `#[ignore]` attribute with the regression report.

```sh
bash scripts/report-regressions.sh
cargo coverage --regressions .local/regressions.log
```

The script stops if a result changes.
The second command repeats the comparison without another battle.
For a complete run, it lists all new passes and changed failures.
For each pass, check that the game reached the condition under test.
For example, a healthy opponent cannot prove that Synchronize worked if neither member got poison.
If the game has the correction, remove the failure row and the applicable `ignore` setting.
For a [test on each side](docs/tests.md#a-test-for-each-side), keep only the setting for a side that still fails.
Remove an empty group and its summary row.
Update the group count and the total. Check the links in the other documents.
Update [the game commit](scripts/game-revision.txt) and all current report links after you verify each result.
If necessary, change the default file name and the [GitHub Actions workflow](.github/workflows/test.yml).

## Documentation

Use [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/STE_downloads.html) for the documentation.
Use the same technical name for the same part of the test software.
Keep game names, Rust identifiers, and commands exact.

## Checks before a commit

1. Apply the Rust format with `cargo fmt --all`.
2. Check the format with `cargo fmt --all --check`.
3. Check the code with Clippy.

   ```sh
   cargo clippy --locked --all-targets --all-features -- -D warnings
   ```

4. Do the tests with `cargo test --release --locked --features rom`.
5. For a change to evolution, do the [item tests](docs/mechanics.md#evolution-items).
6. Examine the files in the commit. Do not include game files, save files, or local test results.

The diagnostic tests cause and catch failures in `target/diagnostics`.
These tests check the images, the message list, the failure report, and the trace.
With the `rom` feature, the test software installs one panic hook for the process.
The hook keeps the assertion text and the source location for each test thread.
It then calls the previous hook.
Two concurrent failures must have separate reports.
