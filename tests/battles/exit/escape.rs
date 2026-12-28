use super::*;

fn trap(item: Item) -> Result<Battle> {
    let mut b = Battle::wild(lead().item(item), mon(SNORLAX, [MEAN_LOOK, DRAGON_RAGE]))?;
    b.turn(SPLASH, MEAN_LOOK)?;
    Ok(b)
}

#[test]
fn mean_look_allows_another_choice_in_the_same_turn() -> Result<()> {
    let mut b = trap(item::NO_ITEM)?;
    let t = b.expect_run_refusal().turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.turns, 2);
    assert_eq!(t.before.player.hp - t.after.player.hp, 40);
    Ok(())
}

#[test]
fn the_refusal_message_explains_mean_look() -> Result<()> {
    let mut b = trap(item::NO_ITEM)?;
    let t = b.expect_run_refusal().turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_has("Can't escape!");
    Ok(())
}

#[test]
fn smoke_ball_bypasses_mean_look() -> Result<()> {
    let mut b = trap(item::SMOKE_BALL)?;
    b.turn(Run, DRAGON_RAGE)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn shadow_tag_blocks_a_faster_player() -> Result<()> {
    let mut b = Battle::wild(
        lead(),
        mon(WOBBUFFET, [SPLASH]).ability(ability::SHADOW_TAG),
    )?;
    let t = b.expect_run_refusal().turn(SPLASH, SPLASH)?;
    t.messages.assert_contains("prevents escape!");
    Ok(())
}

#[test]
fn ghost_ignores_shadow_tag() -> Result<()> {
    let mut b = Battle::wild(
        mon(GASTLY, [SPLASH]),
        mon(WOBBUFFET, [SPLASH]).ability(ability::SHADOW_TAG),
    )?;
    b.turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_successful_escape_skips_the_attack() -> Result<()> {
    let mut b = Battle::wild(lead(), mon(SNORLAX, [DRAGON_RAGE]))?;
    let t = b.turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.before.player.hp, t.after.player.hp);
    Ok(())
}

#[test]
fn a_failed_escape_allows_the_attack() -> Result<()> {
    let mut b = Battle::wild(mon(SNORLAX, [SPLASH]), mon(MEW, [DRAGON_RAGE]))?;
    let t = b.rolls([255]).turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.before.player.hp - t.after.player.hp, 40);
    Ok(())
}

#[test]
fn teleport_ends_a_wild_battle() -> Result<()> {
    let mut b = wild(mon(ABRA, [TELEPORT]))?;
    b.turn(TELEPORT, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn teleport_cannot_escape_a_trainer() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [TELEPORT]), target())?;
    b.turn(TELEPORT, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn roar_makes_the_wild_target_flee() -> Result<()> {
    let mut b = wild(mon(EEVEE, [ROAR]))?;
    b.turn(ROAR, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Fled);
    Ok(())
}

#[test]
fn roar_cannot_end_a_trainer_battle() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [ROAR]), target())?;
    b.turn(ROAR, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}
