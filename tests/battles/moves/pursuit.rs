use pc_test_suite::prelude::*;

fn departure(attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [attack]).ability(ability::NO_GUARD),
        [mon(EEVEE, [SPLASH]), mon(SNORLAX, [SPLASH])],
    )?;
    b.roll_in(24, 23).roll_in(16, 15).turn(attack, switch(2))?;
    assert_eq!(b.opponent().slot, 2);
    Ok(b)
}

#[test]
fn hits_the_member_that_leaves() -> Result<()> {
    let b = departure(PURSUIT)?;
    let old = b.party(Opponent, 1)?;
    assert!(old.hp < old.max_hp);
    Ok(())
}

#[test]
fn does_not_hit_the_replacement() -> Result<()> {
    let b = departure(PURSUIT)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn tackle_spares_the_member_that_leaves() -> Result<()> {
    let b = departure(TACKLE)?;
    let old = b.party(Opponent, 1)?;
    assert_eq!(old.hp, old.max_hp);
    Ok(())
}

#[test]
fn tackle_hits_the_replacement() -> Result<()> {
    let b = departure(TACKLE)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn double_damage_when_the_opponent_switches() -> Result<()> {
    let b = departure(PURSUIT)?;
    let old = b.party(Opponent, 1)?;
    let mut stays = Battle::new(
        mon(RAICHU, [PURSUIT]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]),
    )?;
    stays
        .roll_in(24, 23)
        .roll_in(16, 15)
        .turn(PURSUIT, SPLASH)?;
    let hit = stays.opponent().max_hp - stays.opponent().hp;
    assert!(hit > 0);
    assert_eq!(old.max_hp - old.hp, 2 * hit);
    Ok(())
}
