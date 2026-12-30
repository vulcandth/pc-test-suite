# Test time measurements

Use `cargo battle -- --include-ignored` to run all the battle tests.
Keep the default settings for the opening cache and the display waits.
Keep the screen history. The test software uses these images in the failure reports.

## Full test runs

The suite now uses [vibe-emu-core 1.0.0](https://github.com/vulcandth/vibeEmu/blob/5d5905ee5f9607069d20e9a2c263de7889bb56df/crates/vibe-emu-core/README.md#changes-since-010).
The full runs and the original experiments used [Polished Crystal 1df8af2c][game] and `vibe-emu-core` 0.1.0.
The computer ran Windows 11 and Rust 1.98.1 with six test threads.
The tests used the same game file and symbol file for each run.
The [release build is now the default][release].

These measurements preceded the Trade Center tests.
Each run had 12,274 passes and the same [686 failures](https://github.com/vulcandth/pc-test-suite/blob/32c81cb10025ae9b861fa8fd1e05dd52bb434ccb/docs/regressions.md).
The release build and the build with profile-guided optimization gave identical failure files.
The comparison included 10,338 PNG files and 744 sets of messages, traces, and failure details.

| Build | Elapsed time | CPU time | Average CPU cores in use by the tests |
| --- | ---: | ---: | ---: |
| Previous test profile with optimization for the emulator | 39 min 49 s | 5,762 s | 2.41 |
| Release | 35 min 55 s | 5,187 s | 2.41 |
| Release with profile-guided optimization | 41 min 32 s | 4,232 s | 1.70 |

CPU time is the sum of the time that the processor spent on the test threads.
Elapsed time includes the time that the threads waited for the processor.
Other programs used more of the processor during the last run.
The last run used 18.4% less CPU time than the release run. It took longer to finish.
At 2.41 CPU cores, the estimate for the last run is 29 min 16 s.

The table excludes the initial builds.
The release measurement includes approximately four seconds for Cargo and the test runner.
The other measurements used the test program directly.

### Compiler training

[Profile-guided optimization][pgo] uses measurements from a training run to optimize a second build.
The first build, the training run, and the second build took approximately 17 min 31 s in total.
The training run used 154 tests.
Two comparisons used 283 other tests in all 47 test groups.
The second comparison reversed the order of the builds.
The optimized program used 20% less CPU time on average than the usual release program.
The default commands do not require compiler training.

## Experiments with the emulator and the test software

The sample contained 283 tests. Each comparison used the same test names.
The two control runs used 128 CPU seconds on average.
Emulation used approximately 95% of the CPU time. The failure reports used less than 1%.
The game already skips the title screen. The initial hardware setup used approximately 3%.

| Change from the default settings | CPU time | Result |
| --- | ---: | --- |
| Disable display wait processing with `PC_BATCH_HALT=0` | 324 s | All results agreed. The tests used 2.5 times as much CPU time. |
| Disable the opening cache with `PC_OPENING_CACHE=0` | 138 s | The game started 266 ordinary battles instead of 238. |
| Increase the opening cache from 32 to 256 entries | 127 s | The number of starts stayed at 238. Peak memory increased from 88 to 230 MiB. |
| Save and reuse complete turns | 135 s | The tests reused 23 turns. The extra work increased the total CPU time. |
| Reuse the state before the title screen | 127 s | The change saved approximately one CPU second. |
| Remove the screen history | 128 s | The failure reports lost 120 message images. |
| Disable screen drawing | 123 s | The recorded checkpoints changed in 269 tests. |
| Limit long game delays to three frames | 121 s | Two more tests failed. Synchronize did not return paralysis from Glare or poison from PoisonPowder. |

The delay experiment changed the game timing.
The two additional failures occurred only with this change.
They are not part of the regression count for the standard game.

### Breakpoint processing

The emulator usually checks a list of breakpoints before it executes each instruction.
The experimental code first checks whether the instruction address can match a breakpoint.
For a possible match, it checks the full address and the ROM bank.
It also processes some timer and display updates together.
The emulator still executes each instruction.

An early version changed the saved audio state.
The revised version kept the same audio timing at each check.
It agreed with the original emulator in 691 artificial test cases.
It also agreed at 1,042 checkpoints across 407 different battle tests.
The checks included the saved state and the state after one more instruction.

| Run with the extra state checks | Original emulator | Revised emulator |
| --- | ---: | ---: |
| 283 tests from all 47 test groups | 155.7 CPU s | 105.5 CPU s |
| 26 link battle tests | 118.2 CPU s | 95.3 CPU s |

The extra state checks increased the CPU time in both runs.
Use only the two values in the same row for a comparison.
The revised emulator used 32% less CPU time on the 283 tests.
The full comparison of that experiment is incomplete. The suite uses the published emulator.

## Check of the emulator update

The [link test revision](https://github.com/vulcandth/pc-test-suite/commit/ea23c2446b7727b83fd4be8652b76813cdab2b39) includes the Trade Center tests.
Two full runs used the same Rust test code and the same [reference game][game].
One run used `vibe-emu-core` 0.1.0. The other used 1.0.0.
Both runs included the tests with `#[ignore]`.

| Check | Result for each emulator version |
| --- | ---: |
| Ordinary tests that passed | 12,420 |
| [Known failures](regressions.md) with the expected failure details | 692 |
| Tests with a different result between versions | 0 |
| Failure reports | 756 |
| Screenshots | 10,387 |

The comparison used the test name and the console to match the reports.
All 12,655 files in the reports were identical, including the screenshots, messages, traces, and error details.
The [link tests on cc0884a9](regressions.md) also gave identical reports on both versions.
Other tests ran at the same time. The elapsed times do not give a reliable comparison of speed.

## A game without a cable in version 1.0.0

The [`run_unlinked` function](https://github.com/vulcandth/vibeEmu/blob/5d5905ee5f9607069d20e9a2c263de7889bb56df/crates/vibe-emu-core/src/gameboy/run.rs#L129-L165) can reduce the number of stops for a serial transfer.
The line must be open. A byte must already wait for an external clock.
Without an active transfer, the function calls `run_for_dots`.
It has no argument for a list of instruction breakpoints.

The test software uses `run_until` to stop before each game instruction that the test must check.
During a safe display wait, it uses `run_for_dots`.
The experiment used `run_unlinked` only in this second step.
It also permitted a display wait with a byte on an open line.
Each run used the release build of `vibe-emu-core` 1.0.0 and [game 1df8af2c][game].
The opening cache was off.

| Sample | Display waits | Waits with a pending byte | Usual CPU time | CPU time with `run_unlinked` |
| --- | ---: | ---: | ---: | ---: |
| Six ordinary scenarios | 6,165 | 0 | 3.91 s | 3.98 s |
| Three turns with an external clock request on an open line | 456 | 456 | 1.26 s | 0.57 s |

The six scenarios included an attack, a switch, a capture, both evolution times, and a weather change.
The other sample started with byte `0x42` in the serial port. No clock pulses arrived.
Each time is the mean of two runs. The second comparison used the opposite order.
The saved machine states and the ordinary battle messages agreed.
All 504 display frames in the external clock sample agreed. The byte stayed in the port.

The second sample used about 55% less CPU time with `run_unlinked`.
The ordinary sample had no serial stops and showed no speed improvement.
The suite keeps the existing display waits. For a link, both consoles must still service the cable.

## Check a change

1. Use the same game build, symbols, and test names for both runs.
2. Build each test program before you measure the test time.
3. Use the same number of test threads. Keep other work on the computer to a minimum.
4. Run `cargo battle -- --include-ignored` for each build.
5. Use `cargo runs` to find the two run numbers.
6. Use `cargo failures 1` and `cargo failures 2` with the applicable run numbers.
7. Compare the test names, messages, traces, and screenshots. Equal failure counts can hide differences.

Use `cargo battle diagnostics::waits::` to check display waits.
Use `cargo battle diagnostics::openings::` to compare fresh and repeated openings.
See [the test commands](../README.md#decrease-the-test-time) for the PowerShell and Bash settings.

[game]: https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0
[release]: https://github.com/vulcandth/pc-test-suite/commit/b1daee6eb776ae452d644eb9b19c6752b271adcc
[pgo]: https://doc.rust-lang.org/rustc/profile-guided-optimization.html
