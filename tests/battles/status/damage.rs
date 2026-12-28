use super::*;

#[test]
fn poison_removes_an_eighth_each_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        t.before.player.hp - t.after.player.hp,
        t.before.player.max_hp / 8
    );
    Ok(())
}

#[test]
fn burn_removes_a_sixteenth_each_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        t.before.player.hp - t.after.player.hp,
        t.before.player.max_hp / 16
    );
    Ok(())
}

fn burn(attack: Move, expected: std::cmp::Ordering) -> Result<()> {
    crate::support::Damage::new(mon(MEW, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        Status::Burn,
        Status::Healthy,
        expected,
    )
}

#[test]
fn burn_reduces_physical_damage() -> Result<()> {
    burn(TACKLE, std::cmp::Ordering::Less)
}

#[test]
fn burn_leaves_special_damage_unchanged() -> Result<()> {
    burn(WATER_GUN, std::cmp::Ordering::Equal)
}
