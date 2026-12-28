use super::*;
use ability::{CUTE_CHARM, MAGIC_GUARD};

fn check(t: &Turn, action: Move, ability: Ability) {
    assert_eq!(t.first, Player);
    assert_eq!(t.after_first.player.protected(), action == PROTECT);
    assert_eq!(t.after_first.player.enduring(), action == ENDURE);
    assert_eq!(t.before_residual.player.hp, 1);
    let outcome = if ability == MAGIC_GUARD {
        Outcome::InProgress
    } else {
        Outcome::Lost
    };
    assert_eq!(t.after.outcome, outcome);
    assert_eq!(t.after.player.hp, u16::from(ability == MAGIC_GUARD));
}

fn status(action: Move, condition: Status, ability: Ability) -> Result<()> {
    let hp = if action == PROTECT { 1 } else { 3 };
    let mut b = Battle::new(
        mon(CLEFAIRY, [action])
            .ability(ability)
            .hp(hp)
            .status(condition),
        mon(EEVEE, [NIGHT_SHADE]),
    )?;
    let t = b.turn(action, NIGHT_SHADE)?;
    if action == ENDURE {
        assert_eq!(t.hits.len(), 1);
        assert_eq!(t.hits[0].survival, Some(Survival::Endure));
    } else {
        assert!(t.hits.is_empty());
    }
    check(&t, action, ability);
    Ok(())
}

fn weather(action: Move, movement: Move, ability: Ability) -> Result<()> {
    let mut b = Battle::new(
        mon(CLEFAIRY, [action]).ability(ability).hp(1),
        mon(MEW, [movement]),
    )?;
    let t = b.turn(action, movement)?;
    check(&t, action, ability);
    Ok(())
}

fn prior(action: Move, movement: Move, ability: Ability) -> Result<()> {
    let source = if movement == CURSE { GASTLY } else { MAGIKARP };
    let mut b = Battle::new(
        mon(CLEFAIRY, [SPLASH, action]).ability(ability),
        mon(source, [movement, SPLASH])
            .level(10)
            .item(item::GRIP_CLAW),
    )?;
    if movement != CURSE {
        b.accuracy_roll(Opponent, 0);
    }
    let first = b.turn(SPLASH, movement)?;
    if matches!(movement, WRAP | FIRE_SPIN | WHIRLPOOL) {
        assert!(first.before_residual.player.hp < first.before.player.hp);
        assert_eq!(first.before_residual.player.wrap_turns, 8);
        assert_eq!(first.after.player.wrap_turns, 7);
    }
    let t = b.turn(action, SPLASH)?;
    assert_eq!(t.after_first.player.protected(), action == PROTECT);
    assert_eq!(t.after_first.player.enduring(), action == ENDURE);
    let before = t.before_residual.player;
    let fraction = if movement == CURSE { 4 } else { 8 };
    let loss = if ability == MAGIC_GUARD {
        0
    } else {
        before.max_hp / fraction
    };
    assert_eq!(before.hp - t.after.player.hp, loss);
    Ok(())
}

macro_rules! indirect {
    ($name:ident, $check:ident, $source:expr $(, $loss:literal, $guard:literal)?) => {
        mod $name {
            use super::*;

            #[test]
            $(#[ignore = $loss])?
            fn protect_permits_damage() -> Result<()> {
                $check(PROTECT, $source, CUTE_CHARM)
            }

            #[test]
            $(#[ignore = $guard])?
            fn magic_guard_prevents_damage_during_protect() -> Result<()> {
                $check(PROTECT, $source, MAGIC_GUARD)
            }

            #[test]
            $(#[ignore = $loss])?
            fn endure_permits_damage() -> Result<()> {
                $check(ENDURE, $source, CUTE_CHARM)
            }

            #[test]
            $(#[ignore = $guard])?
            fn magic_guard_prevents_damage_during_endure() -> Result<()> {
                $check(ENDURE, $source, MAGIC_GUARD)
            }
        }
    };
}

indirect!(poison, status, Status::Poison);
indirect!(burn, status, Status::Burn);
indirect!(bad_poison, status, Status::Toxic);
indirect!(sandstorm, weather, SANDSTORM);
indirect!(hail, weather, HAIL);
indirect!(leech_seed, prior, LEECH_SEED);
indirect!(curse, prior, CURSE);
indirect!(
    wrap,
    prior,
    WRAP,
    "The binding damage depends on the current HP. See docs/regressions.md.",
    "The game stops on the first turn of the trap. See docs/regressions.md."
);
indirect!(
    fire_spin,
    prior,
    FIRE_SPIN,
    "The binding damage depends on the current HP. See docs/regressions.md.",
    "The game stops on the first turn of the trap. See docs/regressions.md."
);
indirect!(whirlpool, prior, WHIRLPOOL);
