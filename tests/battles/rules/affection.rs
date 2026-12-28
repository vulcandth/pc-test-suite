use super::*;

fn survive(happiness: u8, enabled: bool, roll: Option<u8>) -> Result<Battle> {
    let mut b = Battle::builder(
        mon(EEVEE, [SPLASH]).hp(1).happiness(happiness),
        mon(MEW, [DRAGON_RAGE]),
    )
    .affection(enabled)
    .start()?;
    if happiness == 255 && enabled {
        b.roll_in(10, 1);
    }
    if let Some(value) = roll {
        b.roll_in(20, value);
    }
    b.turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}

fn endures(friendship: u8, roll: u8, expected: u16) -> Result<()> {
    let b = survive(friendship, true, Some(roll))?;
    assert_eq!(b.player().hp, expected);
    Ok(())
}

#[test]
fn friendship_180_survives_roll_one() -> Result<()> {
    endures(180, 1, 1)
}

#[test]
fn friendship_180_faints_on_roll_two() -> Result<()> {
    endures(180, 2, 0)
}

#[test]
fn friendship_220_survives_roll_two() -> Result<()> {
    endures(220, 2, 1)
}

#[test]
fn friendship_220_faints_on_roll_three() -> Result<()> {
    endures(220, 3, 0)
}

#[test]
fn maximum_friendship_survives_roll_three() -> Result<()> {
    endures(255, 3, 1)
}

#[test]
fn maximum_friendship_faints_on_roll_four() -> Result<()> {
    endures(255, 4, 0)
}

#[test]
fn no_survival_at_179() -> Result<()> {
    let b = survive(179, true, None)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn no_survival_with_the_option_off() -> Result<()> {
    let b = survive(255, false, None)?;
    assert!(b.player().fainted());
    Ok(())
}

#[test]
fn the_message_confirms_survival() -> Result<()> {
    let b = survive(180, true, Some(0))?;
    b.messages().assert_contains("toughed it out");
    Ok(())
}

#[test]
fn no_survival_message_on_a_knockout() -> Result<()> {
    let b = survive(180, true, Some(2))?;
    b.messages().assert_absent("toughed it out");
    Ok(())
}

fn burn(happiness: u8, roll: Option<u8>) -> Result<Battle> {
    let mut b = Battle::builder(user().happiness(happiness).status(Status::Burn), foe())
        .affection(true)
        .start()?;
    if let Some(value) = roll {
        b.roll_in(5, value);
    }
    b.turn(SPLASH, SPLASH)?;
    Ok(b)
}
#[test]
fn friendship_220_can_cure_burn() -> Result<()> {
    let b = burn(220, Some(0))?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn friendship_219_cannot_cure_burn() -> Result<()> {
    let b = burn(219, None)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}

#[test]
fn a_failed_cure_keeps_the_burn() -> Result<()> {
    let b = burn(220, Some(1))?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}

#[test]
fn the_cure_also_updates_the_party() -> Result<()> {
    let b = burn(220, Some(0))?;
    assert_eq!(b.party(Player, 1)?.status, Status::Healthy);
    Ok(())
}

#[test]
fn a_failed_cure_keeps_the_party_status() -> Result<()> {
    let b = burn(220, Some(1))?;
    assert_eq!(b.party(Player, 1)?.status, Status::Burn);
    Ok(())
}

#[test]
fn a_cure_has_a_message() -> Result<()> {
    let b = burn(220, Some(0))?;
    b.messages().assert_contains("became healthy");
    Ok(())
}

#[test]
fn a_failed_cure_has_no_message() -> Result<()> {
    let b = burn(220, Some(1))?;
    b.messages().assert_absent("became healthy");
    Ok(())
}

fn dodge(value: u8) -> Result<Battle> {
    let mut b = Battle::builder(user().happiness(255), mon(EEVEE, [DRAGON_RAGE]))
        .affection(true)
        .start()?;
    b.roll_in(10, value).turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}
#[test]
fn maximum_friendship_can_dodge() -> Result<()> {
    let b = dodge(0)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn a_failed_dodge_takes_damage() -> Result<()> {
    let b = dodge(1)?;
    assert_eq!(b.player().max_hp - b.player().hp, 40);
    Ok(())
}

#[test]
fn a_dodge_has_a_message() -> Result<()> {
    let b = dodge(0)?;
    b.messages().assert_contains("avoided the move");
    Ok(())
}

#[test]
fn a_hit_has_no_dodge_message() -> Result<()> {
    let b = dodge(1)?;
    b.messages().assert_absent("avoided the move");
    Ok(())
}

fn critical(happiness: u8, roll: u8) -> Result<(Battle, u16)> {
    let mut b = Battle::builder(
        mon(MEW, [TACKLE]).happiness(happiness),
        mon(EEVEE, [SPLASH]),
    )
    .affection(true)
    .start()?;
    let t = b.roll_in(24, roll).roll_in(16, 15).turn(TACKLE, SPLASH)?;
    let damage = t.before.opponent.hp - t.after_first.opponent.hp;
    Ok((b, damage))
}
#[test]
fn maximum_friendship_makes_roll_one_critical() -> Result<()> {
    let (_b, damage) = critical(255, 1)?;
    let (_control, normal) = critical(255, 2)?;
    assert!(damage > normal);
    Ok(())
}

#[test]
fn one_less_friendship_keeps_roll_one_normal() -> Result<()> {
    let (_b, damage) = critical(254, 1)?;
    let (_control, normal) = critical(254, 2)?;
    assert_eq!(damage, normal);
    Ok(())
}
