use super::*;
use item::{AIR_BALLOON, JABOCA_BERRY, NO_ITEM, ROWAP_BERRY};

fn strike(target: Mon, movement: Move, level: u8, setup: Move) -> Result<(Battle, Turn)> {
    let mut b = Battle::new(mon(MEW, [SPLASH, movement]).level(level), target)?;
    b.turn(SPLASH, setup)?;
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    assert_eq!(hit.hit_substitute, setup == SUBSTITUTE);
    assert_eq!(hit.substitute_after > 0, setup == SUBSTITUTE && level == 20);
    assert_eq!(hit.damage() > 0, setup != SUBSTITUTE);
    Ok((b, t))
}

fn berry(item: Item, movement: Move, level: u8, setup: Move) -> Result<()> {
    let target = mon(PSYDUCK, [SUBSTITUTE, SPLASH]).item(item);
    let (_b, t) = strike(target, movement, level, setup)?;
    let hp = t.before.player.hp;
    let loss = if setup == SUBSTITUTE { 0 } else { hp / 8 };
    assert_eq!(hp - t.after.player.hp, loss);
    assert_eq!(
        t.after.opponent.item,
        if loss == 0 { item } else { NO_ITEM }
    );
    Ok(())
}

#[test]
fn jaboca_stays_inactive_with_an_intact_substitute() -> Result<()> {
    berry(JABOCA_BERRY, SEISMIC_TOSS, 20, SUBSTITUTE)
}

#[test]
#[ignore = "The game uses the remaining substitute instead of the target of the hit. See docs/regressions.md."]
fn jaboca_stays_inactive_with_a_broken_substitute() -> Result<()> {
    berry(JABOCA_BERRY, SEISMIC_TOSS, 50, SUBSTITUTE)
}

#[test]
fn jaboca_activates_without_a_substitute() -> Result<()> {
    berry(JABOCA_BERRY, SEISMIC_TOSS, 50, SPLASH)
}

#[test]
fn rowap_stays_inactive_with_an_intact_substitute() -> Result<()> {
    berry(ROWAP_BERRY, NIGHT_SHADE, 20, SUBSTITUTE)
}

#[test]
#[ignore = "The game uses the remaining substitute instead of the target of the hit. See docs/regressions.md."]
fn rowap_stays_inactive_with_a_broken_substitute() -> Result<()> {
    berry(ROWAP_BERRY, NIGHT_SHADE, 50, SUBSTITUTE)
}

#[test]
fn rowap_activates_without_a_substitute() -> Result<()> {
    berry(ROWAP_BERRY, NIGHT_SHADE, 50, SPLASH)
}

fn balloon(level: u8, setup: Move) -> Result<()> {
    let target = mon(EEVEE, [SUBSTITUTE, SPLASH]).item(AIR_BALLOON);
    let (_b, t) = strike(target, SEISMIC_TOSS, level, setup)?;
    assert_eq!(t.before.opponent.item, AIR_BALLOON);
    assert_eq!(t.after.opponent.item, NO_ITEM);
    Ok(())
}

#[test]
#[ignore = "The game uses the remaining substitute instead of the target of the hit. See docs/regressions.md."]
fn air_balloon_pops_with_an_intact_substitute() -> Result<()> {
    balloon(20, SUBSTITUTE)
}

#[test]
fn air_balloon_pops_with_a_broken_substitute() -> Result<()> {
    balloon(50, SUBSTITUTE)
}

#[test]
fn air_balloon_pops_without_a_substitute() -> Result<()> {
    balloon(50, SPLASH)
}

#[test]
fn air_balloon_stays_when_the_substitute_takes_no_hit() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH, EARTHQUAKE]),
        mon(EEVEE, [SUBSTITUTE, SPLASH]).item(AIR_BALLOON),
    )?;
    b.turn(SPLASH, SUBSTITUTE)?;
    let t = b.turn(EARTHQUAKE, SPLASH)?;
    assert!(t.hits.is_empty());
    assert_eq!(t.after.opponent.item, AIR_BALLOON);
    Ok(())
}

fn hair(level: u8, setup: Move) -> Result<()> {
    let target = mon(DIGLETT, [SUBSTITUTE, SPLASH])
        .form(form::ALOLAN)
        .ability(ability::TANGLING_HAIR);
    let (_b, t) = strike(target, SEISMIC_TOSS, level, setup)?;
    let change = if setup == SUBSTITUTE { 0 } else { -1 };
    assert_eq!(t.after.player.stage(Speed), change);
    Ok(())
}

#[test]
fn tangling_hair_stays_inactive_with_an_intact_substitute() -> Result<()> {
    hair(20, SUBSTITUTE)
}

#[test]
#[ignore = "The game uses the remaining substitute instead of the target of the hit. See docs/regressions.md."]
fn tangling_hair_stays_inactive_with_a_broken_substitute() -> Result<()> {
    hair(50, SUBSTITUTE)
}

#[test]
fn tangling_hair_activates_without_a_substitute() -> Result<()> {
    hair(50, SPLASH)
}

fn speed(level: u8, setup: Move) -> Result<()> {
    let target = mon(MAGIKARP, [SUBSTITUTE, SPLASH]).ability(ability::RATTLED);
    let (_b, t) = strike(target, NIGHT_SHADE, level, setup)?;
    let change = if setup == SUBSTITUTE { 0 } else { 1 };
    assert_eq!(t.after.opponent.stage(Speed), change);
    Ok(())
}

#[test]
fn rattled_stays_inactive_with_an_intact_substitute() -> Result<()> {
    speed(20, SUBSTITUTE)
}

#[test]
#[ignore = "The game uses the remaining substitute instead of the target of the hit. See docs/regressions.md."]
fn rattled_stays_inactive_with_a_broken_substitute() -> Result<()> {
    speed(50, SUBSTITUTE)
}

#[test]
fn rattled_activates_without_a_substitute() -> Result<()> {
    speed(50, SPLASH)
}

fn user_item(item: Item, level: u8, setup: Move) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH, SEISMIC_TOSS])
            .level(level)
            .item(item)
            .hp(50),
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
    )?;
    b.turn(SPLASH, setup)?;
    let t = b.turn(SEISMIC_TOSS, SPLASH)?;
    let hit = t.hits[0];
    let loss = hit.damage() + hit.substitute_damage();
    assert_eq!(
        loss,
        if level == 50 && setup == SUBSTITUTE {
            32
        } else {
            u16::from(level)
        }
    );
    let hp = match item {
        item::LIFE_ORB => 50 - t.before.player.max_hp / 10,
        item::SHELL_BELL => 50 + loss / 8,
        _ => 50,
    };
    assert_eq!(t.after.player.hp, hp);
    Ok(())
}

#[test]
fn shell_bell_with_an_intact_substitute() -> Result<()> {
    user_item(item::SHELL_BELL, 20, SUBSTITUTE)
}

#[test]
fn shell_bell_with_a_broken_substitute() -> Result<()> {
    user_item(item::SHELL_BELL, 50, SUBSTITUTE)
}

#[test]
fn shell_bell_without_a_substitute() -> Result<()> {
    user_item(item::SHELL_BELL, 50, SPLASH)
}

#[test]
fn life_orb_with_an_intact_substitute() -> Result<()> {
    user_item(item::LIFE_ORB, 20, SUBSTITUTE)
}

#[test]
fn life_orb_with_a_broken_substitute() -> Result<()> {
    user_item(item::LIFE_ORB, 50, SUBSTITUTE)
}

#[test]
fn life_orb_without_a_substitute() -> Result<()> {
    user_item(item::LIFE_ORB, 50, SPLASH)
}

#[test]
fn no_item_with_an_intact_substitute() -> Result<()> {
    user_item(item::NO_ITEM, 20, SUBSTITUTE)
}

#[test]
fn no_item_with_a_broken_substitute() -> Result<()> {
    user_item(item::NO_ITEM, 50, SUBSTITUTE)
}

#[test]
fn no_item_without_a_substitute() -> Result<()> {
    user_item(item::NO_ITEM, 50, SPLASH)
}
