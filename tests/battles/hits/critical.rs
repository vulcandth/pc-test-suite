use super::*;

fn crit(side: Side, first: u8, second: u8, expected: [bool; 2]) -> Result<()> {
    let user = mon(EEVEE, [DOUBLE_KICK]).level(35);
    let target = mon(SNORLAX, [SPLASH]);
    let mut b = match side {
        Player => Battle::new(user, target)?,
        Opponent => Battle::new(target, user)?,
    };
    for value in [first, second] {
        b.roll_in(24, value).roll_in(16, 15);
    }
    let t = match side {
        Player => b.turn(DOUBLE_KICK, SPLASH)?,
        Opponent => b.turn(SPLASH, DOUBLE_KICK)?,
    };
    assert_eq!(t.hits.len(), 2);
    let (a, z) = (t.hits[0], t.hits[1]);
    assert_eq!([a.critical, z.critical], expected);
    assert_eq!(a.damage().cmp(&z.damage()), expected[0].cmp(&expected[1]));
    let messages = t
        .messages
        .as_slice()
        .iter()
        .filter(|m| m.as_str() == "A critical hit!")
        .count();
    assert_eq!(messages, expected.into_iter().filter(|v| *v).count());
    Ok(())
}

#[test]
fn player_only_the_first_kick_is_critical() -> Result<()> {
    crit(Player, 0, 1, [true, false])
}

#[test]
fn player_only_the_second_kick_is_critical() -> Result<()> {
    crit(Player, 1, 0, [false, true])
}

#[test]
fn player_both_kicks_are_critical() -> Result<()> {
    crit(Player, 0, 0, [true, true])
}

#[test]
fn player_neither_kick_is_critical() -> Result<()> {
    crit(Player, 1, 1, [false, false])
}

#[test]
fn opponent_only_the_first_kick_is_critical() -> Result<()> {
    crit(Opponent, 0, 1, [true, false])
}

#[test]
fn opponent_only_the_second_kick_is_critical() -> Result<()> {
    crit(Opponent, 1, 0, [false, true])
}

#[test]
fn opponent_both_kicks_are_critical() -> Result<()> {
    crit(Opponent, 0, 0, [true, true])
}

#[test]
fn opponent_neither_kick_is_critical() -> Result<()> {
    crit(Opponent, 1, 1, [false, false])
}

fn damage(first: u8, second: u8, order: std::cmp::Ordering) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [DOUBLE_KICK]), mon(SNORLAX, [SPLASH]))?;
    for value in [first, second] {
        b.roll_in(24, 23).roll_in(16, value);
    }
    let t = b.turn(DOUBLE_KICK, SPLASH)?;
    assert_eq!(t.hits[0].damage().cmp(&t.hits[1].damage()), order);
    Ok(())
}

#[test]
fn the_first_kick_can_have_the_lower_roll() -> Result<()> {
    damage(0, 15, std::cmp::Ordering::Less)
}

#[test]
fn the_second_kick_can_have_the_lower_roll() -> Result<()> {
    damage(15, 0, std::cmp::Ordering::Greater)
}

#[test]
fn equal_rolls_give_equal_damage() -> Result<()> {
    damage(15, 15, std::cmp::Ordering::Equal)
}

fn five(critical: usize) -> Result<()> {
    let mut b = Battle::new(
        mon(AIPOM, [ICICLE_SPEAR]).ability(ability::SKILL_LINK),
        mon(SNORLAX, [SPLASH]),
    )?;
    for i in 0..5 {
        b.roll_in(24, if i == critical { 0 } else { 1 })
            .roll_in(16, 15);
    }
    let t = b.turn(ICICLE_SPEAR, SPLASH)?;
    assert_eq!(t.hits.len(), 5);
    for (i, h) in t.hits.iter().enumerate() {
        assert_eq!(h.critical, i == critical);
        assert_eq!(h.damage() < t.hits[critical].damage(), i != critical);
    }
    Ok(())
}

#[test]
fn the_first_strike_can_be_the_only_critical_hit() -> Result<()> {
    five(0)
}

#[test]
fn the_second_strike_can_be_the_only_critical_hit() -> Result<()> {
    five(1)
}

#[test]
fn the_third_strike_can_be_the_only_critical_hit() -> Result<()> {
    five(2)
}

#[test]
fn the_fourth_strike_can_be_the_only_critical_hit() -> Result<()> {
    five(3)
}

#[test]
fn the_last_strike_can_be_the_only_critical_hit() -> Result<()> {
    five(4)
}

#[test]
fn a_fixed_damage_move_does_not_copy_the_previous_critical_hit() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]), mon(SNORLAX, [DRAGON_RAGE]))?;
    let t = b.roll_in(24, 0).turn(TACKLE, DRAGON_RAGE)?;
    assert!(t.hits[0].critical);
    assert!(!t.hits[1].critical);
    assert_eq!(t.hits[1].damage(), 40);
    Ok(())
}

#[test]
fn an_ordinary_hit_does_not_set_the_critical_flag() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]), mon(SNORLAX, [DRAGON_RAGE]))?;
    let t = b.roll_in(24, 1).turn(TACKLE, DRAGON_RAGE)?;
    assert!(t.hits.iter().all(|hit| !hit.critical));
    Ok(())
}
