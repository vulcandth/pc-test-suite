use super::*;

#[derive(Clone, Copy)]
enum Cause {
    Explosion,
    DestinyBond,
    DoubleEdge,
    LifeOrb,
    Struggle,
    RockyHelmet,
    IronBarbs,
    Aftermath,
    LiquidOoze,
}

// The first member in each row must lose. The clock role changes between runs.
// Polished Crystal gives priority to damage from the last four effects.
fn finishers(loser: Side, cause: Cause) -> Result<(LinkBattle, LinkTurn)> {
    let (user, target, action, reply) = match cause {
        Cause::Explosion => (
            mon(RAICHU, [EXPLOSION]).hp(1),
            wall().hp(1),
            EXPLOSION,
            SPLASH,
        ),
        Cause::DestinyBond => (
            mon(RAICHU, [DESTINY_BOND]).hp(1),
            wall(),
            DESTINY_BOND,
            TACKLE,
        ),
        Cause::DoubleEdge => (
            wall().hp(4),
            mon(RAICHU, [DOUBLE_EDGE]).hp(1),
            SPLASH,
            DOUBLE_EDGE,
        ),
        Cause::LifeOrb => (
            wall().hp(1),
            mon(RAICHU, [TACKLE]).item(item::LIFE_ORB).hp(1),
            SPLASH,
            TACKLE,
        ),
        Cause::Struggle => (
            wall().hp(1),
            mon(RAICHU, [TACKLE]).pp(TACKLE, 0).hp(1),
            SPLASH,
            STRUGGLE,
        ),
        Cause::RockyHelmet => (
            mon(RAICHU, [TACKLE]).hp(1),
            wall().hp(1).item(item::ROCKY_HELMET),
            TACKLE,
            SPLASH,
        ),
        Cause::IronBarbs => (
            mon(RAICHU, [TACKLE]).hp(1),
            mon(SANDSLASH, [SPLASH])
                .form(form::ALOLAN)
                .ability(ability::IRON_BARBS)
                .hp(1),
            TACKLE,
            SPLASH,
        ),
        Cause::Aftermath => (
            mon(RAICHU, [QUICK_ATTACK]).hp(1),
            mon(ELECTRODE, [SPLASH]).ability(ability::AFTERMATH).hp(1),
            QUICK_ATTACK,
            SPLASH,
        ),
        Cause::LiquidOoze => (
            mon(RAICHU, [ABSORB]).hp(1),
            mon(TENTACOOL, [SPLASH]).ability(ability::LIQUID_OOZE).hp(2),
            ABSORB,
            SPLASH,
        ),
    };
    let mut b = start(loser, user, target)?;
    let t = play(&mut b, loser, action, reply)?;
    for c in [Player, Opponent] {
        let view = t.view(c);
        assert_eq!((view.after.player.hp, view.after.opponent.hp), (0, 0));
    }
    Ok((b, t))
}

fn loss(side: Side, cause: Cause) -> Result<()> {
    let (_battle, t) = finishers(side, cause)?;
    assert_eq!(t.view(side).after.outcome, Outcome::Lost);
    Ok(())
}

fn win(side: Side, cause: Cause) -> Result<()> {
    let (_battle, t) = finishers(side.other(), cause)?;
    assert_eq!(t.view(side).after.outcome, Outcome::Won);
    Ok(())
}

fn message(side: Side, loses: bool) -> Result<()> {
    let (_battle, t) = finishers(if loses { side } else { side.other() }, Cause::Explosion)?;
    let trainer = if side == Player { "PB" } else { "PA" };
    let expected = if loses {
        format!("Lost against {trainer}!")
    } else {
        format!("{trainer} was defeated!")
    };
    let actual = t
        .view(side)
        .messages
        .as_slice()
        .last()
        .expect("link result message");
    assert_eq!(actual, &expected);
    Ok(())
}

fn total(side: Side, loses: bool, per_trainer: bool) -> Result<()> {
    let (mut b, _) = finishers(if loses { side } else { side.other() }, Cause::Explosion)?;
    b.finish()?;
    let score = if per_trainer {
        b.record(side)?.1
    } else {
        b.score(side)?
    };
    assert_eq!(score, if loses { LOSS } else { WIN });
    Ok(())
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_explosion_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::Explosion)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_explosion_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::Explosion)
}

both_sides!(explosion_second_faint_is_a_win, win(Cause::Explosion));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_destiny_bond_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::DestinyBond)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_destiny_bond_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::DestinyBond)
}

both_sides!(destiny_bond_second_faint_is_a_win, win(Cause::DestinyBond));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_double_edge_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::DoubleEdge)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_double_edge_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::DoubleEdge)
}

both_sides!(double_edge_second_faint_is_a_win, win(Cause::DoubleEdge));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_life_orb_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::LifeOrb)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_life_orb_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::LifeOrb)
}

both_sides!(life_orb_second_faint_is_a_win, win(Cause::LifeOrb));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_struggle_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::Struggle)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_struggle_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::Struggle)
}

both_sides!(struggle_second_faint_is_a_win, win(Cause::Struggle));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_rocky_helmet_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::RockyHelmet)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_rocky_helmet_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::RockyHelmet)
}

both_sides!(rocky_helmet_second_faint_is_a_win, win(Cause::RockyHelmet));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_iron_barbs_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::IronBarbs)
}

#[test]
#[ignore = "The consoles disagree about the final knockout. See docs/regressions.md."]
fn opponent_iron_barbs_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::IronBarbs)
}

both_sides!(
    iron_barbs_second_faint_is_a_win,
    win(Cause::IronBarbs),
    ignore_player = "The consoles disagree about the final knockout. See docs/regressions.md."
);

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_aftermath_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::Aftermath)
}

#[test]
#[ignore = "The consoles disagree about the final knockout. See docs/regressions.md."]
fn opponent_aftermath_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::Aftermath)
}

both_sides!(
    aftermath_second_faint_is_a_win,
    win(Cause::Aftermath),
    ignore_player = "The consoles disagree about the final knockout. See docs/regressions.md."
);

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_liquid_ooze_first_faint_is_a_loss() -> Result<()> {
    loss(Player, Cause::LiquidOoze)
}

#[test]
#[ignore = "The consoles disagree about the final knockout. See docs/regressions.md."]
fn opponent_liquid_ooze_first_faint_is_a_loss() -> Result<()> {
    loss(Opponent, Cause::LiquidOoze)
}

both_sides!(
    liquid_ooze_second_faint_is_a_win,
    win(Cause::LiquidOoze),
    ignore_player = "The consoles disagree about the final knockout. See docs/regressions.md."
);

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_explosion_shows_a_loss_for_the_user() -> Result<()> {
    message(Player, true)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_explosion_shows_a_loss_for_the_user() -> Result<()> {
    message(Opponent, true)
}

both_sides!(explosion_shows_a_win_for_the_target, message(false));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_explosion_adds_one_loss_to_the_total() -> Result<()> {
    total(Player, true, false)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_explosion_adds_one_loss_to_the_total() -> Result<()> {
    total(Opponent, true, false)
}

both_sides!(explosion_adds_one_win_to_the_total, total(false, false));

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn player_explosion_adds_one_loss_against_this_trainer() -> Result<()> {
    total(Player, true, true)
}

#[test]
#[ignore = "The losing console changes the link loss to a draw. See docs/regressions.md."]
fn opponent_explosion_adds_one_loss_against_this_trainer() -> Result<()> {
    total(Opponent, true, true)
}

both_sides!(
    explosion_adds_one_win_against_this_trainer,
    total(false, true)
);
