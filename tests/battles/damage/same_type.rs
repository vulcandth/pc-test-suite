use super::*;

// Mew has 120 Defense and 120 Special Defense. All the moves have neutral effectiveness.
// An odd damage value has an integer bonus. For example, 13 + floor(13 / 2) = 19.
fn check(side: Side, user: Mon, movement: Move, expected: u16) -> Result<()> {
    let target = mon(MEW, [SPLASH]);
    let (mut b, p, o, victim) = match side {
        Player => (Battle::new(user, target)?, movement, SPLASH, Opponent),
        Opponent => (Battle::new(target, user)?, SPLASH, movement, Player),
    };
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(p, o)?;
    assert_eq!(
        t.before.active(victim).hp - t.before_residual.active(victim).hp,
        expected
    );
    Ok(())
}

#[test]
fn a_single_type_gives_the_bonus_only_once() -> Result<()> {
    check(
        Player,
        mon(EEVEE, [TACKLE]).ability(ability::RUN_AWAY),
        TACKLE,
        19,
    )
}

#[test]
fn a_second_copy_of_the_type_does_not_double_the_bonus_for_the_opponent() -> Result<()> {
    check(
        Opponent,
        mon(EEVEE, [TACKLE]).ability(ability::RUN_AWAY),
        TACKLE,
        19,
    )
}

#[test]
fn adaptability_doubles_the_base_damage() -> Result<()> {
    check(
        Player,
        mon(EEVEE, [TACKLE]).ability(ability::ADAPTABILITY),
        TACKLE,
        26,
    )
}

#[test]
fn adaptability_does_not_double_a_different_type() -> Result<()> {
    check(
        Player,
        mon(EEVEE, [DRAGON_CLAW]).ability(ability::ADAPTABILITY),
        DRAGON_CLAW,
        24,
    )
}

#[test]
fn a_move_of_the_first_type_gets_the_bonus() -> Result<()> {
    check(Player, mon(DODRIO, [TACKLE]), TACKLE, 31)
}

#[test]
fn a_move_of_the_second_type_gets_the_bonus() -> Result<()> {
    check(Player, mon(DODRIO, [DRILL_PECK]), DRILL_PECK, 60)
}

#[test]
fn the_same_power_without_a_matching_type_has_no_bonus() -> Result<()> {
    check(Player, mon(DODRIO, [DRAGON_CLAW]), DRAGON_CLAW, 40)
}

#[test]
fn the_opponent_gets_the_bonus_for_its_first_type() -> Result<()> {
    check(Opponent, mon(PIDGEOT, [HYPER_VOICE]), HYPER_VOICE, 69)
}

#[test]
fn the_opponent_gets_the_bonus_for_its_second_type() -> Result<()> {
    check(Opponent, mon(PIDGEOT, [GUST]), GUST, 31)
}

#[test]
fn the_opponent_gets_no_bonus_for_a_different_type() -> Result<()> {
    check(Opponent, mon(PIDGEOT, [WATER_GUN]), WATER_GUN, 21)
}

// Porygon moves before Snorlax. Analytic gives no additional damage.
fn conversion(convert: bool, movement: Move, expected: u16) -> Result<()> {
    let mut b = Battle::new(
        mon(PORYGON, [CONVERSION, WATER_GUN, TACKLE, SPLASH]).ability(ability::ANALYTIC),
        mon(SNORLAX, [SPLASH]),
    )?;
    if convert {
        b.choose_move(WATER_GUN).turn(CONVERSION, SPLASH)?;
    } else {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(movement, SPLASH)?;
    assert_eq!(t.first, Player);
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, expected);
    Ok(())
}

#[test]
fn conversion_gives_the_bonus_to_the_new_type() -> Result<()> {
    conversion(true, WATER_GUN, 24)
}

#[test]
fn water_gun_has_no_bonus_before_conversion() -> Result<()> {
    conversion(false, WATER_GUN, 16)
}

#[test]
fn conversion_removes_the_bonus_from_the_old_type() -> Result<()> {
    conversion(true, TACKLE, 18)
}

#[test]
fn tackle_gets_the_bonus_before_conversion() -> Result<()> {
    conversion(false, TACKLE, 27)
}
