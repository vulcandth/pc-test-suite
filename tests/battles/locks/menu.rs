use super::*;
use MoveRestriction::{AssaultVest, NoPp};

fn choices(
    side: Side,
    pp: u8,
    held: Item,
    options: &[Move],
    blocked: &[(Move, MoveRestriction)],
) -> Result<()> {
    let user = mon(EEVEE, [GROWL, TACKLE, SPLASH, WATER_GUN])
        .item(held)
        .pp(TACKLE, pp)
        .pp(WATER_GUN, 0);
    let b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let menu = b.fight_menu(side)?;
    assert_eq!(
        menu.actions,
        options
            .iter()
            .copied()
            .map(Action::Move)
            .collect::<Vec<_>>()
    );
    assert_eq!(menu.blocked, blocked);
    for &movement in options {
        b.check_action(side, movement)?;
    }
    for &(movement, _) in blocked {
        assert!(b.check_action(side, movement).is_err());
    }
    assert_eq!(
        b.check_action(side, STRUGGLE).is_ok(),
        options == [STRUGGLE]
    );
    Ok(())
}

#[test]
fn player_one_attack_is_available_with_assault_vest() -> Result<()> {
    choices(
        Player,
        1,
        item::ASSAULT_VEST,
        &[TACKLE],
        &[
            (GROWL, AssaultVest),
            (SPLASH, AssaultVest),
            (WATER_GUN, NoPp),
        ],
    )
}

#[test]
fn player_one_pp_allows_the_attack_and_status_moves_without_the_vest() -> Result<()> {
    choices(
        Player,
        1,
        item::NO_ITEM,
        &[GROWL, TACKLE, SPLASH],
        &[(WATER_GUN, NoPp)],
    )
}

#[test]
fn player_vest_and_zero_attack_pp_require_struggle() -> Result<()> {
    choices(
        Player,
        0,
        item::ASSAULT_VEST,
        &[STRUGGLE],
        &[
            (GROWL, AssaultVest),
            (TACKLE, NoPp),
            (SPLASH, AssaultVest),
            (WATER_GUN, NoPp),
        ],
    )
}

#[test]
fn player_status_moves_remain_at_zero_attack_pp_without_the_vest() -> Result<()> {
    choices(
        Player,
        0,
        item::NO_ITEM,
        &[GROWL, SPLASH],
        &[(TACKLE, NoPp), (WATER_GUN, NoPp)],
    )
}

#[test]
fn opponent_one_attack_is_available_with_assault_vest() -> Result<()> {
    choices(
        Opponent,
        1,
        item::ASSAULT_VEST,
        &[TACKLE],
        &[
            (GROWL, AssaultVest),
            (SPLASH, AssaultVest),
            (WATER_GUN, NoPp),
        ],
    )
}

#[test]
fn opponent_one_pp_allows_the_attack_and_status_moves_without_the_vest() -> Result<()> {
    choices(
        Opponent,
        1,
        item::NO_ITEM,
        &[GROWL, TACKLE, SPLASH],
        &[(WATER_GUN, NoPp)],
    )
}

#[test]
fn opponent_vest_and_zero_attack_pp_require_struggle() -> Result<()> {
    choices(
        Opponent,
        0,
        item::ASSAULT_VEST,
        &[STRUGGLE],
        &[
            (GROWL, AssaultVest),
            (TACKLE, NoPp),
            (SPLASH, AssaultVest),
            (WATER_GUN, NoPp),
        ],
    )
}

#[test]
fn opponent_status_moves_remain_at_zero_attack_pp_without_the_vest() -> Result<()> {
    choices(
        Opponent,
        0,
        item::NO_ITEM,
        &[GROWL, SPLASH],
        &[(TACKLE, NoPp), (WATER_GUN, NoPp)],
    )
}

#[test]
fn an_unidentified_ghost_requires_fight() -> Result<()> {
    let b = Battle::builder(mon(EEVEE, [TACKLE]), mon(GASTLY, [SPLASH]))
        .wild_kind(WildKind::Ghost)
        .start()?;
    assert_eq!(b.fight_menu(Player)?.actions, [Fight]);
    assert_eq!(b.fight_menu(Opponent)?.actions, [Action::Move(SPLASH)]);
    Ok(())
}

#[test]
fn an_ordinary_wild_ghost_allows_move_selection() -> Result<()> {
    let b = Battle::wild(mon(EEVEE, [TACKLE]), mon(GASTLY, [SPLASH]))?;
    assert_eq!(b.fight_menu(Player)?.actions, [Action::Move(TACKLE)]);
    Ok(())
}

#[test]
fn a_battle_result_has_no_fight_menu() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [DRAGON_RAGE]), mon(SNORLAX, [SPLASH]).hp(40))?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    assert!(b.fight_menu(Player).is_err());
    assert!(b.fight_menu(Opponent).is_err());
    Ok(())
}

#[test]
fn the_menu_keeps_the_next_accuracy_roll() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [AQUA_TAIL]), mon(SNORLAX, [SPLASH]))?;
    b.accuracy_roll(Player, 90);
    let first = b.fight_menu(Player)?;
    assert_eq!(b.fight_menu(Player)?, first);
    let t = b.turn(AQUA_TAIL, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].roll, 90);
    assert!(t.hits.is_empty());
    Ok(())
}

#[test]
fn the_menu_keeps_the_next_hit() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [AQUA_TAIL]), mon(SNORLAX, [SPLASH]))?;
    b.accuracy_roll(Player, 89);
    assert_eq!(b.fight_menu(Player)?.actions, [Action::Move(AQUA_TAIL)]);
    let t = b.turn(AQUA_TAIL, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    Ok(())
}
