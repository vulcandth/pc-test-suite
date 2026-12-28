use super::*;
use Status::{Healthy, Poison};
use ability::{POISON_TOUCH, RUN_AWAY, SHIELD_DUST, STICKY_HOLD};
use item::{COVERT_CLOAK, NO_ITEM};

fn contact(side: Side, ability: Ability, held: Item, roll: u8, expected: Status) -> Result<()> {
    let user = mon(CATERPIE, [SPLASH]).item(held).ability(ability);
    let attacker = mon(GRIMER, [TACKLE]).ability(POISON_TOUCH);
    let mut b = battle(side, user, attacker)?;
    b.roll_in(24, 23)
        .accuracy_roll(side.other(), 0)
        .optional_roll_in(10, roll);
    let t = play(&mut b, side, SPLASH, TACKLE)?;
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.after.active(side).status, expected);
    assert_eq!(t.after.active(side).item, held);
    Ok(())
}

fn source(side: Side, ability: Ability, attack: Move, expected: Status) -> Result<()> {
    let user = mon(GRIMER, [attack]).ability(ability);
    let mut b = battle(side, user, mon(EEVEE, [SPLASH]))?;
    b.roll_in(24, 23)
        .accuracy_roll(side, 0)
        .optional_roll_in(10, 2);
    let t = play(&mut b, side, attack, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.after.active(side.other()).status, expected);
    Ok(())
}

#[test]
#[ignore = "Poison Touch bypasses two forms of protection. See docs/regressions.md."]
fn player_shield_dust_blocks_poison_touch() -> Result<()> {
    contact(Player, SHIELD_DUST, NO_ITEM, 2, Healthy)
}

#[test]
#[ignore = "Poison Touch bypasses two forms of protection. See docs/regressions.md."]
fn player_covert_cloak_blocks_poison_touch() -> Result<()> {
    contact(Player, RUN_AWAY, COVERT_CLOAK, 2, Healthy)
}

#[test]
fn player_contact_poisons_on_2() -> Result<()> {
    contact(Player, RUN_AWAY, NO_ITEM, 2, Poison)
}

#[test]
fn player_contact_does_not_poison_on_3() -> Result<()> {
    contact(Player, RUN_AWAY, NO_ITEM, 3, Healthy)
}

#[test]
fn player_tackle_poisons_with_poison_touch() -> Result<()> {
    source(Player, POISON_TOUCH, TACKLE, Poison)
}

#[test]
fn player_tackle_does_not_poison_with_sticky_hold() -> Result<()> {
    source(Player, STICKY_HOLD, TACKLE, Healthy)
}

#[test]
fn player_water_gun_makes_no_contact() -> Result<()> {
    source(Player, POISON_TOUCH, WATER_GUN, Healthy)
}

#[test]
#[ignore = "Poison Touch bypasses two forms of protection. See docs/regressions.md."]
fn opponent_shield_dust_blocks_poison_touch() -> Result<()> {
    contact(Opponent, SHIELD_DUST, NO_ITEM, 2, Healthy)
}

#[test]
#[ignore = "Poison Touch bypasses two forms of protection. See docs/regressions.md."]
fn opponent_covert_cloak_blocks_poison_touch() -> Result<()> {
    contact(Opponent, RUN_AWAY, COVERT_CLOAK, 2, Healthy)
}

#[test]
fn opponent_contact_poisons_on_2() -> Result<()> {
    contact(Opponent, RUN_AWAY, NO_ITEM, 2, Poison)
}

#[test]
fn opponent_contact_does_not_poison_on_3() -> Result<()> {
    contact(Opponent, RUN_AWAY, NO_ITEM, 3, Healthy)
}

#[test]
fn opponent_tackle_poisons_with_poison_touch() -> Result<()> {
    source(Opponent, POISON_TOUCH, TACKLE, Poison)
}

#[test]
fn opponent_tackle_does_not_poison_with_sticky_hold() -> Result<()> {
    source(Opponent, STICKY_HOLD, TACKLE, Healthy)
}

#[test]
fn opponent_water_gun_makes_no_contact() -> Result<()> {
    source(Opponent, POISON_TOUCH, WATER_GUN, Healthy)
}
