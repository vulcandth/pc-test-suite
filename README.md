# pc-test-suite

[![Test](https://github.com/vulcandth/pc-test-suite/actions/workflows/test.yml/badge.svg)](https://github.com/vulcandth/pc-test-suite/actions/workflows/test.yml)

Write a battle as a Rust test. [vibe-emu-core](https://crates.io/crates/vibe-emu-core) runs the actual [Polished Crystal](https://github.com/Rangi42/polishedcrystal) Game Boy Color code. The harness supplies two parties and the decisions normally made in the menus and by the trainer AI.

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

Each `turn(player, opponent)` runs both choices in the order the game determines, including end-of-turn effects. The battle pauses before the next turn begins. The first snapshot already includes send-out abilities.

## Run the tests

You need Rust 1.88 or newer. `cargo test --locked` runs the harness checks without game files. **`cargo battle` runs the battle suite** and requires a local `.gbc` and matching RGBDS `.sym`. The suite never opens a player save.

### With an existing build

Set `PC_ROM` to the file you built. The default symbol path has the same name with a `.sym` extension. Set `PC_SYM` separately if needed.

```powershell
$env:PC_ROM = 'C:\games\polishedcrystal\polishedcrystal-3.3.0.gbc'
cargo battle
```

```sh
export PC_ROM=/path/to/polishedcrystal-3.3.0.gbc
cargo battle
```

### With a fresh checkout

Install Git, Bash, GNU Make, C and C++ compilers, and [RGBDS 1.0.5](https://github.com/gbdev/rgbds/releases/tag/v1.0.5). Follow the game's [build instructions](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/INSTALL.md) for your platform. On Windows, use WSL or an MSYS2 shell with the build tools on PATH.

```sh
git clone https://github.com/vulcandth/pc-test-suite.git
cd pc-test-suite
bash scripts/build-rom.sh
cargo battle
```

The script builds the standard game at [8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194) under `.local/polishedcrystal`. It reuses an existing checkout there without changing branches. It looks in `.local/rgbds` before PATH. The default input is `.local/polishedcrystal/polishedcrystal-3.3.0.gbc`.

| Command | Scope |
| --- | --- |
| `cargo battle growl` | Tests whose names contain `growl` |
| `cargo battle switches::` | Switching tests |
| `cargo battle -- --list` | All battle test names |
| `cargo test --locked --features rom` | Harness checks and battles |

## Write a test

Add a `#[test]` to a file under [tests/battles](tests/battles). A new file needs one `mod` line in [main.rs](tests/battles/main.rs). Use the game’s [constant names](src/ids.rs). The prelude imports all species and moves. Qualify items, abilities, natures and types with `item::`, `ability::`, `nature::` and `types::`.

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

- A team can be one `mon`, an array or a vector of up to six. Party slots start at **1**. Give each member one to four distinct moves. Movesets can ignore learnsets to isolate a mechanic.
- Defaults are level 50, full HP and PP, Hardy, first ability, 15 DVs and zero EVs. Configure `.level(37)`, `.hp(20)`, `.pp(GROWL, 2)`, `.status(Status::Burn)`, `.ability(ability::NO_GUARD)`, `.nature(nature::ADAMANT)`, `.form(2)`, `.female(true)` or `.happiness(160)`. DVs and EVs use game order (HP, Attack, Defense, Speed, Sp. Atk, Sp. Def).
- Use `Continue` during a locked turn, e.g. `b.turn(DIG, SPLASH)?` followed by `b.turn(Continue, SPLASH)?`. `STRUGGLE` requires all moves to be unusable.
- For a faint or pivot, `b.send_in(Player, 3).turn(SPLASH, QUICK_ATTACK)?` selects the replacement. The default is the first healthy bench slot. Forced random switches still use the game’s selection.
- `let t = b.turn(TACKLE, SPLASH)?;` gives `t.first` and four snapshots. Use `t.before`, `t.after_first`, `t.before_residual` and `t.after` to distinguish the two actions from poison, healing and other end-of-turn effects. If a move ends the battle, later snapshots show the terminal state.
- Assert with ordinary Rust macros. Examples include `b.player().pp(TACKLE)`, `b.opponent().status`, `b.party(Player, 2)?.hp`, `b.state().weather` and `b.state().outcome`. Read less common fields by symbol with `b.emulator().byte("wPlayerProtectCount")?`.

### Control randomness

The default seed is `0x50435453`. Use `Battle::builder(player, opponent).seed(42).start()?` for a different initial value. The game also samples the hardware divider, so compare seeded runs on the same build with the same action sequence.

For a precise branch, supply return bytes for the next calls to `BattleRandom` during **one turn**. Normal RNG resumes when those bytes run out. Unused bytes are an error. The values are raw bytes, so the game can discard a value and roll again. See [the accuracy and paralysis tests](tests/battles/rng.rs).

```rust
let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
b.rolls([90]).turn(THUNDER_WAVE, SPLASH)?;
assert_eq!(b.opponent().status, Status::Healthy);
```

## Diagnose a failure

Keep `b` alive while asserting. A panic during a test, a turn error or an emulation failure during setup saves `failure.png` and `trace.txt` in a per-test directory under `artifacts/`. The trace includes the seed, teams, decisions, state and program counter. The runner also saves frames from the last turn's reached checkpoints (`before.png`, `after-first.png` and `before-residual.png`).

The test output prints the directory. Set `PC_ARTIFACTS` to change its root. Use `b.screenshot("target/checkpoint.png")?` for a manual capture.

The [GitHub check](.github/workflows/test.yml) builds the pinned game and keeps failure screenshots and traces for seven days. ROMs, saves, symbols and screenshots are excluded from the checkout.

## Scope

The starting point is a single trainer battle with abilities, natures, modern EV limits, the physical/special split and Set style. Text advances automatically. Battle scene animations and XP prompts are disabled. The runner stops when victory or defeat is decided. It skips overworld events, trainer AI decisions, bag menus, rewards and post-battle scripts.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the emulator boundaries, how to add coverage and how to update the pinned game revision.
