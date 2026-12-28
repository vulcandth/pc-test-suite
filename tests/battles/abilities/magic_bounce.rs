use pc_test_suite::prelude::*;

fn growl(target: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(ESPEON, [SPLASH]).ability(target),
        mon(EEVEE, [GROWL]).pp(GROWL, 3),
    )?;
    b.turn(SPLASH, GROWL)?;
    Ok(b)
}

#[test]
#[ignore = "Upstream #1763. Magic Bounce repeats the move"]
fn reflects_growl() -> Result<()> {
    let b = growl(ability::MAGIC_BOUNCE)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn no_reflection_without_magic_bounce() -> Result<()> {
    let b = growl(ability::SYNCHRONIZE)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn protects_the_target_from_growl() -> Result<()> {
    let b = growl(ability::MAGIC_BOUNCE)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn growl_lowers_attack_without_magic_bounce() -> Result<()> {
    let b = growl(ability::SYNCHRONIZE)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
#[ignore = "Upstream #1763. Magic Bounce repeats the move"]
fn reflected_move_costs_one_pp() -> Result<()> {
    let b = growl(ability::MAGIC_BOUNCE)?;
    assert_eq!(b.opponent().pp(GROWL), 2);
    Ok(())
}

#[test]
fn direct_move_costs_one_pp() -> Result<()> {
    let b = growl(ability::SYNCHRONIZE)?;
    assert_eq!(b.opponent().pp(GROWL), 2);
    Ok(())
}

#[test]
#[ignore = "Upstream #1763. Magic Bounce repeats the move"]
fn reflection_does_not_announce_the_targets_move_for_the_foe() -> Result<()> {
    let b = growl(ability::MAGIC_BOUNCE)?;
    b.messages().assert_absent("Foe Eevee used Splash!");
    Ok(())
}

#[test]
fn direct_move_announces_the_attackers_move() -> Result<()> {
    let b = growl(ability::SYNCHRONIZE)?;
    b.messages().assert_has("Foe Eevee used Growl!");
    Ok(())
}

#[test]
fn an_attack_with_damage_hits_the_target() -> Result<()> {
    let mut b = Battle::new(
        mon(ESPEON, [SPLASH]).ability(ability::MAGIC_BOUNCE),
        mon(EEVEE, [TACKLE]),
    )?;
    b.turn(SPLASH, TACKLE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
