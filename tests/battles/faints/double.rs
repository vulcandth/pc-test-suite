use BattleFormat::{Standard, Tower};
use Cause::*;
use pc_test_suite::prelude::*;

enum Cause {
    Explosion,
    Struggle,
    DestinyBond,
    Poison,
    DoubleEdge,
    LifeOrb,
    Aftermath,
    Helmet,
    Barbs,
    Ooze,
    Seed,
}

fn check(
    format: BattleFormat,
    cause: Cause,
    user: Side,
    first_faint: Side,
    expected: Outcome,
) -> Result<()> {
    let target = mon(EEVEE, [SPLASH]).hp(1);
    let (attacker, other, a, b) = match cause {
        Explosion => (mon(MEW, [EXPLOSION]), target, EXPLOSION, SPLASH),
        Struggle => (
            mon(MEW, [TACKLE]).pp(TACKLE, 0).hp(1),
            target,
            STRUGGLE,
            SPLASH,
        ),
        DestinyBond => (
            mon(JOLTEON, [DESTINY_BOND]).hp(1),
            mon(SNORLAX, [TACKLE]),
            DESTINY_BOND,
            TACKLE,
        ),
        Poison => (
            mon(MEW, [SPLASH]).status(Status::Poison).hp(1),
            target.status(Status::Poison),
            SPLASH,
            SPLASH,
        ),
        DoubleEdge => (mon(MEW, [DOUBLE_EDGE]).hp(1), target, DOUBLE_EDGE, SPLASH),
        LifeOrb => (
            mon(MEW, [TACKLE]).hp(1).item(item::LIFE_ORB),
            target,
            TACKLE,
            SPLASH,
        ),
        Aftermath => (
            mon(MEW, [QUICK_ATTACK]).hp(1),
            mon(ELECTRODE, [SPLASH]).ability(ability::AFTERMATH).hp(1),
            QUICK_ATTACK,
            SPLASH,
        ),
        Helmet => (
            mon(MEW, [TACKLE]).hp(1),
            target.item(item::ROCKY_HELMET),
            TACKLE,
            SPLASH,
        ),
        Barbs => (
            mon(MEW, [TACKLE]).hp(1),
            mon(SANDSLASH, [SPLASH])
                .form(form::ALOLAN)
                .ability(ability::IRON_BARBS)
                .hp(1),
            TACKLE,
            SPLASH,
        ),
        Ooze => (
            mon(MEW, [GIGA_DRAIN]).hp(1),
            mon(TENTACOOL, [SPLASH])
                .ability(ability::LIQUID_OOZE)
                .hp(14),
            GIGA_DRAIN,
            SPLASH,
        ),
        Seed => (
            mon(MEW, [LEECH_SEED]).hp(1),
            mon(TENTACOOL, [SPLASH])
                .ability(ability::LIQUID_OOZE)
                .hp(14),
            LEECH_SEED,
            SPLASH,
        ),
    };
    let (p, o, pm, om) = if user == Player {
        (attacker, other, a, b)
    } else {
        (other, attacker, b, a)
    };
    let mut battle = Battle::builder(p, o).format(format).start()?;
    if a == LEECH_SEED {
        battle.accuracy_roll(user, 0);
    }
    let t = battle.turn(pm, om)?;
    assert!(t.after.player.fainted() && t.after.opponent.fainted());
    let order: Vec<_> = t
        .messages
        .as_slice()
        .iter()
        .filter(|line| line.ends_with(" fainted!"))
        .map(|line| {
            if line.starts_with("The foe ") {
                Opponent
            } else {
                Player
            }
        })
        .collect();
    let expected_order = if first_faint == Player {
        [Player, Opponent]
    } else {
        [Opponent, Player]
    };
    assert_eq!(order, expected_order, "{:?}", t.messages);
    assert_eq!(t.after.outcome, expected);
    battle.finish()
}

#[test]
fn standard_loss_when_player_uses_explosion() -> Result<()> {
    check(Standard, Explosion, Player, Player, Outcome::Lost)
}

#[test]
fn tower_loss_when_player_uses_explosion() -> Result<()> {
    check(Tower, Explosion, Player, Player, Outcome::Lost)
}

#[test]
fn standard_loss_when_opponent_uses_explosion() -> Result<()> {
    check(Standard, Explosion, Opponent, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_when_opponent_uses_explosion() -> Result<()> {
    check(Tower, Explosion, Opponent, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_when_player_uses_struggle() -> Result<()> {
    check(Standard, Struggle, Player, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_when_player_uses_struggle() -> Result<()> {
    check(Tower, Struggle, Player, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_when_opponent_uses_struggle() -> Result<()> {
    check(Standard, Struggle, Opponent, Player, Outcome::Lost)
}

#[test]
fn tower_loss_when_opponent_uses_struggle() -> Result<()> {
    check(Tower, Struggle, Opponent, Player, Outcome::Lost)
}

#[test]
fn standard_loss_when_player_uses_destiny_bond() -> Result<()> {
    check(Standard, DestinyBond, Player, Player, Outcome::Lost)
}

#[test]
fn tower_loss_when_player_uses_destiny_bond() -> Result<()> {
    check(Tower, DestinyBond, Player, Player, Outcome::Lost)
}

#[test]
fn standard_loss_when_opponent_uses_destiny_bond() -> Result<()> {
    check(Standard, DestinyBond, Opponent, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_when_opponent_uses_destiny_bond() -> Result<()> {
    check(Tower, DestinyBond, Opponent, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_when_faster_player_faints_from_poison() -> Result<()> {
    check(Standard, Poison, Player, Player, Outcome::Lost)
}

#[test]
fn tower_loss_when_faster_player_faints_from_poison() -> Result<()> {
    check(Tower, Poison, Player, Player, Outcome::Lost)
}

#[test]
fn standard_loss_when_faster_opponent_faints_from_poison() -> Result<()> {
    check(Standard, Poison, Opponent, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_when_faster_opponent_faints_from_poison() -> Result<()> {
    check(Tower, Poison, Opponent, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_player_using_double_edge() -> Result<()> {
    check(Standard, DoubleEdge, Player, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_with_player_using_double_edge() -> Result<()> {
    check(Tower, DoubleEdge, Player, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_opponent_using_double_edge() -> Result<()> {
    check(Standard, DoubleEdge, Opponent, Player, Outcome::Lost)
}

#[test]
fn tower_loss_with_opponent_using_double_edge() -> Result<()> {
    check(Tower, DoubleEdge, Opponent, Player, Outcome::Lost)
}

#[test]
fn standard_loss_with_player_using_life_orb() -> Result<()> {
    check(Standard, LifeOrb, Player, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_with_player_using_life_orb() -> Result<()> {
    check(Tower, LifeOrb, Player, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_opponent_using_life_orb() -> Result<()> {
    check(Standard, LifeOrb, Opponent, Player, Outcome::Lost)
}

#[test]
fn tower_loss_with_opponent_using_life_orb() -> Result<()> {
    check(Tower, LifeOrb, Opponent, Player, Outcome::Lost)
}

#[test]
fn standard_loss_with_player_against_aftermath() -> Result<()> {
    check(Standard, Aftermath, Player, Player, Outcome::Lost)
}

#[test]
fn tower_loss_with_player_against_aftermath() -> Result<()> {
    check(Tower, Aftermath, Player, Player, Outcome::Lost)
}

#[test]
fn standard_loss_with_opponent_against_aftermath() -> Result<()> {
    check(Standard, Aftermath, Opponent, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_with_opponent_against_aftermath() -> Result<()> {
    check(Tower, Aftermath, Opponent, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_player_against_rocky_helmet() -> Result<()> {
    check(Standard, Helmet, Player, Player, Outcome::Lost)
}

#[test]
fn tower_loss_with_player_against_rocky_helmet() -> Result<()> {
    check(Tower, Helmet, Player, Player, Outcome::Lost)
}

#[test]
fn standard_loss_with_opponent_against_rocky_helmet() -> Result<()> {
    check(Standard, Helmet, Opponent, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_with_opponent_against_rocky_helmet() -> Result<()> {
    check(Tower, Helmet, Opponent, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_player_against_iron_barbs() -> Result<()> {
    check(Standard, Barbs, Player, Player, Outcome::Lost)
}

#[test]
fn tower_loss_with_player_against_iron_barbs() -> Result<()> {
    check(Tower, Barbs, Player, Player, Outcome::Lost)
}

#[test]
fn standard_loss_with_opponent_against_iron_barbs() -> Result<()> {
    check(Standard, Barbs, Opponent, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_with_opponent_against_iron_barbs() -> Result<()> {
    check(Tower, Barbs, Opponent, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_player_against_liquid_ooze_on_giga_drain() -> Result<()> {
    check(Standard, Ooze, Player, Player, Outcome::Lost)
}

#[test]
fn tower_loss_with_player_against_liquid_ooze_on_giga_drain() -> Result<()> {
    check(Tower, Ooze, Player, Player, Outcome::Lost)
}

#[test]
fn standard_loss_with_opponent_against_liquid_ooze_on_giga_drain() -> Result<()> {
    check(Standard, Ooze, Opponent, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_with_opponent_against_liquid_ooze_on_giga_drain() -> Result<()> {
    check(Tower, Ooze, Opponent, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_player_against_liquid_ooze_on_leech_seed() -> Result<()> {
    check(Standard, Seed, Player, Opponent, Outcome::Lost)
}

#[test]
fn tower_win_with_player_against_liquid_ooze_on_leech_seed() -> Result<()> {
    check(Tower, Seed, Player, Opponent, Outcome::Won)
}

#[test]
fn standard_loss_with_opponent_against_liquid_ooze_on_leech_seed() -> Result<()> {
    check(Standard, Seed, Opponent, Player, Outcome::Lost)
}

#[test]
fn tower_loss_with_opponent_against_liquid_ooze_on_leech_seed() -> Result<()> {
    check(Tower, Seed, Opponent, Player, Outcome::Lost)
}
