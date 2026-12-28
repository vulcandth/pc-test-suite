# Working on pc-test-suite

## Add one regression

1. Find the closest example in [tests/battles](tests/battles). Give the test a behavior name such as `dig_does_not_spend_pp_twice`.
2. Set up the smallest parties that exercise it. Use `SPLASH` on the passive side if appropriate. Avoid incidental speed ties, abilities and held items.
3. Use one `turn` call per game turn. Keep only assertions relevant to the behavior. Prefer a before/after difference to a literal HP value when damage depends on a species' base HP.
4. Run `cargo battle partial_test_name`. Check that an intentionally wrong expectation fails for the right reason. Restore the expectation and run the full suite.
5. If you suspect a game bug, inspect the frame, trace and corresponding game routine. Do not implement the expected behavior in Rust to make the test green.

## How the driver works

The test process shares immutable ROM bytes and symbols. Every battle gets its own CGB and cartridge. No boot ROM, battery file, RAM dump, modified game or pre-recorded save state is required.

| Module | Responsibility |
| --- | --- |
| [rom](src/rom.rs) | Parse RGBDS bank and address pairs. Check the title, instruction anchors and move table before running. |
| [emulator](src/emulator.rs) | Run to bank-qualified breakpoints, read physical RAM, call routines using the game stack and bank switcher, capture the LCD. |
| [setup](src/setup.rs) | Boot through hardware initialization. At `CrystalIntroSequence` build both trainer parties, call `GetBaseData`, `CalcExpAtLevel` and `CalcPkmnStats`, then enter `DoBattle`. |
| [turn](src/turn.rs) | Validate decisions with `CheckLockedIn`, `CheckUsableMove` and `UserCanSwitch`. Supply the AI and menu choices. Resume execution to the next `BattleTurn` or terminal decision. |
| [state](src/state.rs) | Read the active structs, party slots and field. Decode big-endian HP, packed counters and the ninth species bit. |
| [battle](src/battle.rs) | Public fixture builder, decisions, previous snapshots and failure handling. |

All entry points are labels from the matching `.sym`. The hook at `BattleRandom` returns only explicitly scripted bytes. The driver leaves speed, damage, PP expenditure, status and residual effects to the game. A failed turn invalidates that battle. Use a fresh fixture after an error. Increase `Battle::builder(...).frame_budget(3600)` for an unusually long turn.

For non-battle checks use `Emulator::new(Rom::configured()?)?`, `run_to` and the symbol-based RAM helpers. The public `gb` field gives access to the underlying `vibe_emu_core::GameBoy`. Add new high-level helpers in separate modules so individual tests can stay short.

## Follow a change to Polished Crystal

For an ordinary change, rebuild the external checkout and point `PC_ROM` and, if necessary, `PC_SYM` at the outputs. Both must come from the same build. The runtime checks detect common mismatches but cannot prove that every symbol is current. The reference configuration is the standard game build.

To refresh the baseline, update the commit in [scripts/build-rom.sh](scripts/build-rom.sh), the README and, if needed, the default filename and CI toolchain. The helper preserves an existing checkout, so explicitly build the selected revision in a fresh directory or use your own checkout. Review changes to [battle core](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/core.asm), RAM labels, structure layouts and option flags.

```sh
cargo run --locked --bin sync_ids -- /path/to/polishedcrystal --check
# To refresh names and numeric IDs after reviewing the upstream changes
cargo run --locked --bin sync_ids -- /path/to/polishedcrystal
git diff -- src/ids.rs
```

The generator reads the sequential species, move, item, ability, nature and type declarations. It preserves reserved slots. Aliases such as `BRICK_BREAK` use the canonical slot (`ROCK_SMASH`). Keep game sources and built data out of commits.

## Before submitting

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --features rom
```

Only the test target with the `rom` feature requires game files. Diagnostic self-tests deliberately cause and catch a failure under `target/diagnostics` to verify the saved PNG and trace.
