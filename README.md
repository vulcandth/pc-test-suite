# pc-test-suite

[![Test](https://github.com/vulcandth/pc-test-suite/actions/workflows/test.yml/badge.svg)](https://github.com/vulcandth/pc-test-suite/actions/workflows/test.yml)

This Rust test suite checks battles and link trades in [Polished Crystal](https://github.com/Rangi42/polishedcrystal).
The [vibe-emu-core 1.0.0](https://crates.io/crates/vibe-emu-core/1.0.0) emulator executes the game code.
An ordinary battle uses one emulator. A [link battle](#write-a-link-battle-test) or a [trade](#write-a-trade-test) uses two emulators.
The test suite does not open a game save file.

```rust
use pc_test_suite::prelude::*;

#[test]
fn growl_lowers_target_attack_one_stage() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}
```

## Prepare the test suite

1. Install Git.
2. Install Rust 1.88 or a later version.
3. Get the test suite.

   ```sh
   git clone https://github.com/vulcandth/pc-test-suite.git
   ```

4. Go to the test directory.

   ```sh
   cd pc-test-suite
   ```

5. Select one of the two procedures below.

### Use an available game build

The game file (`.gbc`) and the symbol file (`.sym`) must come from the same build.
The default symbol file has the same path as the game file with a `.sym` extension.

1. Set `PC_ROM` to the path of the game file.

   **PowerShell**

   ```powershell
   $env:PC_ROM = 'C:\games\polishedcrystal\polishedcrystal-3.3.0.gbc'
   ```

   **Bash**

   ```sh
   export PC_ROM=/path/to/polishedcrystal/polishedcrystal-3.3.0.gbc
   ```

2. If the symbol file has a different path, set `PC_SYM` to that path.
3. Start the battle tests.

   ```sh
   cargo battle
   ```

### Make a game build

The [build script](scripts/build-rom.sh) uses [revision 1df8af2c](https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0).
The default game file is `.local/polishedcrystal/polishedcrystal-3.3.0.gbc`.
If `.local/polishedcrystal` already contains a checkout, the script keeps its current revision.

1. Install Bash, GNU Make, and the C and C++ compilers.
2. Install [RGBDS 1.0.5](https://github.com/gbdev/rgbds/releases/tag/v1.0.5). The script checks `.local/rgbds` before `PATH`.
3. On Windows, open an MSYS2 or WSL shell.
4. Make the game build.

   ```sh
   bash scripts/build-rom.sh
   ```

5. Start the battle tests.

   ```sh
   cargo battle
   ```

For platform information, refer to the [game installation instructions](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/INSTALL.md).

## Select the tests

By default, `cargo battle` skips tests that have the `#[ignore]` attribute.
To include these tests, put `-- --include-ignored` after the test name or the module name.
The first `--` tells Cargo to send the remaining arguments to the test program.

```sh
cargo battle abilities::chlorophyll:: -- --include-ignored
```

The test program still uses the filter.
If the module has no ignored tests, `--include-ignored` does not change the list of tests.

| Tests to run | Command |
| --- | --- |
| All Magic Bounce tests except the ignored tests | `cargo battle abilities::magic_bounce::` |
| All Magic Bounce tests, including the ignored tests | `cargo battle abilities::magic_bounce:: -- --include-ignored` |
| Only the ignored Magic Bounce tests | `cargo regressions abilities::magic_bounce::` |
| All battle tests, including the ignored tests | `cargo battle -- --include-ignored` |

To see the test names without a test run, add `--list` after `--include-ignored`.
If a test fails, Cargo returns a failure code. Compare the results with the [known failures](docs/regressions.md).
Use [the run history](#find-and-repeat-failed-tests) to find and repeat the failed tests.
To check the log and the display images, refer to [Check all battles in one run](CONTRIBUTING.md#check-all-battles-in-one-run).

### Other test commands

| Command | Function |
| --- | --- |
| `cargo test --locked` | Check the test software without game files. |
| `cargo battle` | Do the battle tests except the ignored tests. |
| `cargo coverage` | Compare the test index and the game constants. |
| `cargo battle abilities::chlorophyll::` | Select the usual Chlorophyll tests. |
| `cargo battle moves::tackle::` | Select all the Tackle tests. |
| `cargo battle moves::` | Select the tests in the move modules. |
| `cargo battle copying::` | Check [Transform, Imposter, Sketch and Metronome](docs/mechanics.md#moves-and-abilities-that-copy-a-target). |
| `cargo battle power::reversal::` | Check the HP limit for each change in Reversal power. |
| `cargo battle power::low_kick::` | Check [weight and regional forms](docs/mechanics.md#low-kick-and-weight). |
| `cargo battle power::magnitude::` | Check each Magnitude level, Dig and message order. |
| `cargo battle locks::rollout::` | Check consecutive hits and the Defense Curl bonus. |
| `cargo battle power::hidden_power::` | Check all 64 DV combinations and the type after Transform. |
| `cargo battle pay_day::` | Check Pay Day hits, coin totals, messages and payments. |
| `cargo battle items::leftovers::` | Select the Leftovers tests. |
| `cargo battle link::` | Check the Cable Club, [link battles](docs/tests.md#link-battles), [trades](docs/tests.md#link-trades), and other names that contain `link::`. |
| `cargo battle link::club::` | Check the room, game options, protocol, and Mail. |
| `cargo battle link::trade::` | Run the usual Trade Center tests. |
| `cargo battle link::trade:: -- --include-ignored` | Add the known failures to the Trade Center tests. |
| `cargo battle link::trade::evolution::` | Check trade evolutions and the items in the saved party. |
| `cargo regressions link::trade::summary::` | Repeat the [failed summary checks](docs/regressions.md#trade-summaries-with-unequal-party-sizes). |
| `cargo regressions link::` | Repeat all the failed link checks. |
| `cargo battle ai::` | Check trainer decisions, items, and switches. |
| `cargo battle switches::` | Check replacements, traps, Baton Pass, Pursuit, and switch items. |
| `cargo battle switches::opening::` | Check party selections before turn 1. |
| `cargo battle switches::style::` | Check the Set, Switch, and Predict options. |
| `cargo battle natures::` | Check all 25 natures with the option on and off. |
| `cargo battle rules::` | Check the game options for stats, damage, affection, and XP. |
| `cargo battle rules::weather::` | Check map weather, messages, and damage. |
| `cargo battle rules::tower::` | Check Battle Tower rules. |
| `cargo battle type_chart::` | Check standard and inverse type matchups. |
| `cargo battle stages::` | Check all stat stages on both sides. |
| `cargo battle stages::accuracy::` | Check the boundary between a hit and a miss. |
| `cargo battle status::` | Check sleep, confusion, and other status effects. |
| `cargo battle berries::` | Check when a Berry takes effect and which Pokémon uses it. |
| `cargo battle ownership::` | Check [held item transfers](docs/mechanics.md#item-ownership) and the items after battle. |
| `cargo battle post_battle::` | Check [post-battle rewards](docs/tests.md#post-battle-rewards), Eggs, and Natural Cure. |
| `cargo battle health::` | Check HP costs, recovery, recoil, and knockouts. |
| `cargo battle screens::` | Check Reflect, Light Screen, Safeguard, and Mist. |
| `cargo battle weather::` | Check weather, its duration, and its effects on both teams. |
| `cargo battle locks::` | Check PP, the Fight menu, and moves that take more than one turn. |
| `cargo battle protection::` | Check Protect, Endure, and the order of survival effects. |
| `cargo battle counterattacks::` | Check [Counter and Mirror Coat](docs/mechanics.md#counter-and-mirror-coat) after a hit or a switch. |
| `cargo battle hits::` | Check each strike, the HP of substitutes, and effects between hits. |
| `cargo battle damage::` | Check damage rolls, critical hits, and type bonuses. |
| `cargo battle hazards::` | Check Spikes, Toxic Spikes, and Rapid Spin. |
| `cargo battle rules::inverse::` | Check complete turns in inverse battles. |
| `cargo battle level::` | Check experience, effort values, and new moves. |
| `cargo battle exit::` | Check forfeits, party data, and rewards. |
| `cargo battle wild::` | Check wild battles and escape. |
| `cargo battle wild::roaming::` | Check escape decisions and the saved HP and status. |
| `cargo battle contest::` | Check Park Balls and the contest entry. |
| `cargo battle safari::` | Check Safari Balls, bait, rocks, and escape. |
| `cargo battle bag::potion::` | Check the use of a Potion. |
| `cargo battle capture::` | Check ball throws, captures, and PC boxes. |
| `cargo battle capture::critical::` | Check the critical capture limits and the Catch Charm. |
| `cargo battle capture::rate::` | Check the effects of HP and status. |
| `cargo battle growl` | Select tests with `growl` in the name. |
| `cargo battle messages::` | Check the text in the battle and evolution messages. |
| `cargo battle evolution::` | Check evolution in battles, after battles, and in trades. |
| `cargo battle evolution:: -- --skip link::trade::` | Check evolution during and after a battle only. |
| `cargo battle evolution::cancellation::` | Check the B button, party slots, held items and cancellation messages. |
| `cargo battle evolution::critical_hits::` | Check three critical hits with Galarian Farfetch'd. |
| `cargo battle evolution::everstone::` | Compare Everstone and Leftovers for each evolution method. |
| `cargo regressions evolution::` | Check [the separate evolution results](docs/regressions.md#everstone-and-the-evolution-method). |
| `cargo regressions` | Check all [separate regression tests](docs/regressions.md). |
| `cargo battle -- --list` | Show the names of the battle tests. |
| `cargo test --release --locked --features rom` | Do the Rust and battle tests except the ignored tests. |

The tables give the test files and the number of tests in each group.

- [160 abilities](docs/abilities.md)
- [255 moves](docs/moves.md)
- [137 held items](docs/items.md)
- [85 items in the battle Bag](docs/bag.md)

See [the evolution tests](docs/mechanics.md#evolution-items) for items that a member needs for evolution.

GitHub runs the Rust and documentation checks on pushes to `main` and on pull requests.
These checks do not start the emulator.

To run the game tests on GitHub, open the [Test workflow](https://github.com/vulcandth/pc-test-suite/actions/workflows/test.yml).
Select **Run workflow**. Select the branch and start the run.
The baseline job runs the usual tests and reports the separate results.
The other game job checks the usual evolution tests and the separate item consumption tests against [the proposed correction](https://github.com/Rangi42/polishedcrystal/pull/1785).

## Find and repeat failed tests

Each `cargo battle`, `cargo regressions`, or `cargo rerun` test run has a separate directory.
For example, `artifacts/000012-2026-12-29_19-43-50Z/` is the directory for run 12.
The date and time are in UTC. The number increases with each run.
The time in `cargo runs` includes the time to build the battle tests.
A list of test names (`--list`) does not start a run.

1. Run the tests. For example, use `cargo battle moves::pain_split:: -- --include-ignored`.
2. Use `cargo runs` to see the run numbers, commands, times, and results.
3. Use `cargo failures` to see the names of the failed tests in the last run.
4. After a change, use `cargo rerun` to repeat only those tests with the current game files.

To select an earlier run, give its number. In the examples below, replace `12` with the applicable number.

| Command | Function |
| --- | --- |
| `cargo failures 12 --summary` | Show the totals and the number of failures in each module. |
| `cargo failures 12` | Show one failed test name on each line. |
| `cargo rerun 12` | Repeat the failed tests from run 12. |
| `cargo failures 12 > failed.txt` | Save the list to a file. |
| `cargo rerun --file failed.txt` | Repeat the tests in the file. |
| `cargo failures --log battles.log > failed.txt` | Get the failed test names from a complete test log. |

The repeat command uses the full name of each test. It includes ignored tests that failed.
It uses a new directory. The results of the previous run stay in their directory.
An empty list starts no tests. If you remove or rename a test, correct the name in a copy of the list.
Use `--file` with that copy. If the last run is incomplete, select a complete run by number.

The run directory contains `command.txt`, `battles.log`, `summary.txt`, and `failures.txt`.
Use the [failure reports](#examine-a-failure) in this directory to examine the display images.
The tests of the report functions use `target/diagnostics/` for their own checks.
A direct `cargo test` command does not make a run list.

## Decrease the test time

See the [test time measurements](docs/performance.md) for the full suite and the results of the speed tests.

Use a test name or a module name to select the tests for a change.
For example, use `cargo battle stages::damage::` to check the effect of stat stages on damage.

`cargo battle`, `cargo regressions`, and `cargo rerun` use the optimized release build by default.
The first build can take several minutes. Cargo uses the same build again if the code and build options do not change.
You can keep `--release` in an existing command.
To include the ignored tests, use `cargo battle -- --include-ignored`.
The `cargo test` command also optimizes the code. Its default test profile keeps the debug assertions.

The software skips the title screen and disables the battle animations.
The game executes the entry effects before the first decision.
The test process keeps up to 32 ordinary battle openings, eight link battle openings, and eight trade openings in memory.
The teams, seed, options, Bag items, and entry choices must match.
The opening includes the machine state, messages, and display images.
Each test uses separate emulator memory. The test applies initial stat stages after the opening.
A call to `BattleBuilder::rom` always starts the game again.

Set `PC_OPENING_CACHE` to `0` to start the game again for each battle.
Remove the variable to enable the cache.
Use `cargo battle diagnostics::openings::` to check the results with fresh and repeated openings.

The emulator can also process several clock cycles together when the CPU waits for the display.
It still runs each instruction and completes each frame.
Set `PC_BATCH_HALT` to `0` to disable this function.
Use `cargo battle diagnostics::waits::` to compare the frames with the usual emulator steps.
See the [`run_unlinked` measurements](docs/performance.md#a-game-without-a-cable-in-version-100) for a game without a cable.

Set each variable in the shell that runs Cargo.
These examples disable one function at a time.

**PowerShell**

```powershell
$env:PC_OPENING_CACHE = '0'
cargo battle bag::lure_ball::
Remove-Item Env:PC_OPENING_CACHE

$env:PC_BATCH_HALT = '0'
cargo battle bag::lure_ball::
Remove-Item Env:PC_BATCH_HALT
```

**Bash or WSL**

In Bash, each setting applies to one command.

```bash
PC_OPENING_CACHE=0 cargo battle bag::lure_ball::
PC_BATCH_HALT=0 cargo battle bag::lure_ball::
```

Run the diagnostics with both variables removed to check the default behavior.

## Write a battle test

1. Select a file in [tests/battles](tests/battles).
2. If you make a new file, add its module to the parent module.
3. Add one Rust test for one result.
4. Give each side a team.
5. Write one `turn` call for each turn.
6. Use a Rust assertion to check the result.
7. Add a control test. Change only the condition that causes the result.

```rust
use pc_test_suite::prelude::*;

#[test]
fn switching_clears_an_attack_boost() -> Result<()> {
    let player = [
        mon(SCYTHER, [SWORDS_DANCE, QUICK_ATTACK]).level(40),
        mon(EEVEE, [TACKLE]).item(item::LEFTOVERS),
    ];
    let mut b = Battle::new(player, mon(MAGIKARP, [SPLASH]))?;

    b.turn(SWORDS_DANCE, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
```

The first argument of `turn` is the player action.
The second argument is the opponent action.
Use `Auto` for this argument to let the [game select the action](docs/tests.md#opponent-decisions).
The game sets the action order.
The emulator stops before the next turn or at the battle result.

You can also check the text that the game puts in the message box.

```rust
let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
let turn = b.turn(GROWL, SPLASH)?;
turn.messages.assert_has("Foe Magikarp's Attack fell!");
```

Refer to [Message tests](docs/tests.md#message-tests) for partial text, message order, and the complete message list.

- [Test instructions](docs/tests.md) give the team options, the turn data, and the controls for random values.
- The [source index](docs/sources.md) lists each article, game file, and simulator reference.
- [Source priority](docs/mechanics.md#source-of-the-expected-result) gives the order for checking an expected result.
- [Battle rules](docs/mechanics.md) give the references for each test group.
- The [failure audit](docs/failure-audit.md) compares the original failures with the Japanese Pokémon Wiki.
- The [cartridge test results](docs/cartridge-audit.md) identify the game and the evidence for each comparison.
- The [passing test audit](docs/passing-audit.md) gives the findings and the changes to the tests.
- The [catalog audit](docs/catalog-audit.md) links each ability, move, and item to its test and article.
- [Contributor instructions](CONTRIBUTING.md) give the checks for a change to the test software or the game.
- Use [one battle run](CONTRIBUTING.md#check-all-battles-in-one-run) to check all results against the regression report.

## Write a link battle test

The two consoles start in the Colosseum.
Each console sends its own team and its own action through the cable.
The `player` field on the second console gives the second trainer's local member.

```rust
use pc_test_suite::prelude::*;

#[test]
fn the_second_console_receives_the_attack_drop() -> Result<()> {
    let mut b = LinkBattle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    let turn = b.turn(GROWL, SPLASH)?;
    assert_eq!(turn.view(Opponent).after.player.stage(Attack), -1);
    turn.assert_synced();
    Ok(())
}
```

See [Link battles](docs/tests.md#link-battles) for replacements, random values, and saved results.

## Write a trade test

Give each trainer a party. Select one slot from each party. Slot numbers start at 1.
Use `trade` when both trainers accept. The game must save on both consoles.

```rust
use pc_test_suite::prelude::*;

#[test]
fn steelix_does_not_keep_the_metal_coat() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(EEVEE, [TACKLE]),
        mon(ONIX, [TACKLE]).item(item::METAL_COAT),
    )?;
    game.trade(1, 1)?.assert_synced();
    let received = game.saved(Player, 1)?;
    assert_eq!(received.species, STEELIX);
    assert_eq!(received.item, item::NO_ITEM);
    Ok(())
}
```

For the [control](tests/battles/link/trade/evolution.rs), remove the Metal Coat. The saved party must contain Onix.
See [Link trades](docs/tests.md#link-trades) to cancel an offer, inspect a summary, or repeat a trade.

## Examine a failure

Keep the `Battle`, `LinkBattle`, `CableClub`, or `LinkTrade` variable in scope for each assertion.
If a helper returns a battle and a turn, use `let (_battle, t) = helper()?;`.
The pattern `(_, t)` discards the battle before the assertion.
If an assertion fails, the test software saves the display image and the trace.
An emulator error during battle setup or a turn also starts this procedure.

1. Find the directory name in the test output. The default directory is under `artifacts/`.
2. Open `failure.txt` to read the error, seed, last action, and last 12 lines of messages.
3. Open `messages.txt` to read the messages for each turn.
4. Open `trace.txt` to examine the teams, random seed, actions, messages, items, and program counter.
5. Compare the images for the last turn.

The short report includes the available priority, Speed tie, accuracy, escape, and capture checks for the last turn.
The report lists the optional random values that the test supplied.
Separate lines show which values the game used.
Each hit shows the move type.
It also shows the HP before damage, after damage, and after item effects.
The full trace also includes the choices that the test supplied.

| File | Contents |
| --- | --- |
| `failure.png` | The last complete display image at the failure. |
| `settled.png` | A copy of the display after four more vertical blank periods. |
| `message-01.png` to `message-10.png` | Up to ten recent display images with changes in the text area. |
| `before.png`, `after-first.png`, `before-residual.png` | The display at the start of the turn, after the first action, and before the final effects. |
| `before-recovery.png`, `before-recovery-02.png`, and subsequent images | The HP bar before recovery. Each number identifies the hit. |
| `hit.png`, `hit-02.png`, and subsequent images | The display at the end of the damage routine for each strike. |
| `evolution-choice.png` | The display when the game reads B to cancel an evolution. |
| `evolution-cancelled.png` | The message that confirms the cancellation. |
| `before-evolution.png`, `evolution.png` | The display before the evolution check and the last message image before the name change. |
| `next-member.png`, `next-member-02.png` | The first and second replacement questions in a wild battle. |
| `forfeit.png` | The selection to stop or continue a trainer battle. |
| `forget-move.png`, `stop-learning.png` | The choices when a member has four moves. |
| `switch-offer.png` | The display when the trainer offers a switch. |
| `contest-offer.png` | The display when the player can change the contest entry. |
| `fled.png`, `out-of-balls.png` | The display before battle exit when the target leaves or the contest balls are empty. |
| `link-result.png`, `link-record.png` | The link result and the score table before the game clears the display. |
| `trade-summary.png`, `trade-prompt.png` | The selected member or the question before a trade. |
| `trade-refused.png`, `trade-canceled.png` | The reason for a refusal or the cancellation message. |
| `trade-completed.png`, `trade-exit.png` | The completion message or the party screen before exit. |
| `victory.png`, `loss.png`, `draw.png`, `capture.png`, `escape.png` | The display before `finish` completes the battle. |

The test software saves only the images that are available.
For repeated choices, the next file names have the suffixes `-02`, `-03`, and so on.
The report keeps each evolution image across turns and after victory.
It uses a temporary copy of the emulator for `settled.png`.
The copy runs the game delay routine to complete the display update.
If the game stops at `Crash`, the copy waits for the error screen.
This procedure does not change the battle under test.
If the copy cannot complete the update, `trace.txt` gives the cause.

Set `PC_ARTIFACTS` to change the parent directory for the runs.
Use the same value for `cargo runs`, `cargo failures`, and `cargo rerun`.
To check the failure files, run `cargo coverage --artifacts LOG DIRECTORY`.
Use the path of `battles.log` for `LOG`. Use the run directory or its parent directory for `DIRECTORY`.
The command checks the summary, the message log and the trace for each failed test.
It decodes `failure.png`, `settled.png` and each frame in the trace.
Each image must have 160 × 144 pixels.
The game can clear the display at battle exit.
If both final images are blank, open the last `message-` image.
The command checks that this image is available and has visible content.
A CPU fault can prevent the copy from drawing a later image.
In this case, the command checks the fault in the trace.
It requires a nonblank `failure.png` and the last nonblank message image.
A link failure must have a report for each console.
After a link battle ends with `finish`, the command also checks the result and record images.
The [regression script](scripts/report-regressions.sh) does this check after each run.

To save an image in a test, use `b.screenshot("target/checkpoint.png")?;`.
For the delayed image, use `b.emulator().settled_screenshot("target/display.png")?;`.

[GitHub Actions](.github/workflows/test.yml) keeps the logs and failure files from manual runs for seven days.
The repository does not contain game files, symbol files, save files, or test images.
