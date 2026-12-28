use super::*;

fn falkner(hp: u16) -> Result<Battle> {
    Battle::builder(player(), mon(EEVEE, [DRAGON_RAGE]).hp(hp))
        .trainer(trainer::FALKNER)
        .start()
}

#[test]
fn the_default_trainer_has_no_medicine() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.trainer_items()?, [item::NO_ITEM; 2]);
    Ok(())
}

#[test]
fn falkner_has_one_super_potion() -> Result<()> {
    let b = falkner(1)?;
    assert_eq!(b.trainer_items()?, [item::SUPER_POTION, item::NO_ITEM]);
    Ok(())
}

#[test]
fn falkner_heals_a_weak_member() -> Result<()> {
    let mut b = falkner(1)?;
    decision(&mut b, use_item(item::SUPER_POTION))?;
    Ok(())
}

#[test]
fn falkner_attacks_at_full_hp() -> Result<()> {
    let mut b = falkner(130)?;
    decision(&mut b, DRAGON_RAGE)?;
    Ok(())
}

#[test]
#[ignore = "Trainer potions use old HP values. See docs/regressions.md."]
fn the_super_potion_restores_sixty_hp() -> Result<()> {
    let mut b = falkner(1)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().hp, 61);
    Ok(())
}

#[test]
fn a_scripted_attack_skips_the_heal() -> Result<()> {
    let mut b = falkner(1)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.opponent().hp, 1);
    Ok(())
}

#[test]
fn the_super_potion_leaves_the_inventory() -> Result<()> {
    let mut b = falkner(1)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?, [item::NO_ITEM; 2]);
    Ok(())
}

#[test]
fn the_super_potion_stays_after_an_attack() -> Result<()> {
    let mut b = falkner(130)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?[0], item::SUPER_POTION);
    Ok(())
}

#[test]
fn an_item_takes_the_place_of_the_attack() -> Result<()> {
    let mut b = falkner(1)?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.before.player.hp, t.after.player.hp);
    Ok(())
}

#[test]
fn without_an_item_the_attack_takes_place() -> Result<()> {
    let mut b = falkner(1)?;
    b.turn(SPLASH, Auto)?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.before.player.hp - t.after.player.hp, 40);
    Ok(())
}

#[test]
fn a_full_heal_cures_sleep() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [SPLASH]).status(Status::Sleep(4)))
        .trainer(trainer::CHUCK)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn chuck_keeps_full_heal_at_full_health() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [SPLASH]))
        .trainer(trainer::CHUCK)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?[0], item::FULL_HEAL);
    Ok(())
}

fn whitney(hp: u16) -> Result<Battle> {
    Battle::builder(player(), mon(SNORLAX, [DRAGON_RAGE]).hp(hp))
        .trainer(trainer::WHITNEY)
        .start()
}

#[test]
fn whitney_uses_a_hyper_potion_at_one_hp() -> Result<()> {
    let mut b = whitney(1)?;
    decision(&mut b, use_item(item::HYPER_POTION))?;
    Ok(())
}

#[test]
fn whitney_saves_the_hyper_potion_at_full_hp() -> Result<()> {
    let mut b = whitney(235)?;
    decision(&mut b, DRAGON_RAGE)?;
    Ok(())
}

#[test]
#[ignore = "Trainer potions use old HP values. See docs/regressions.md."]
fn the_hyper_potion_restores_120_hp() -> Result<()> {
    let mut b = whitney(1)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().hp, 121);
    Ok(())
}

#[test]
fn a_scripted_move_preserves_the_hyper_potion() -> Result<()> {
    let mut b = whitney(1)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.trainer_items()?[0], item::HYPER_POTION);
    Ok(())
}

#[test]
fn the_item_message_identifies_the_super_potion() -> Result<()> {
    let mut b = falkner(1)?;
    b.turn(SPLASH, Auto)?
        .messages
        .assert_has("Leader Falkner used Super Potion on Eevee!");
    Ok(())
}

#[test]
fn no_item_message_without_a_heal() -> Result<()> {
    let mut b = falkner(130)?;
    b.turn(SPLASH, Auto)?
        .messages
        .assert_absent("Leader Falkner used Super Potion on Eevee!");
    Ok(())
}

#[test]
fn a_max_potion_fills_the_hp_bar() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1))
        .trainer(trainer::CAL)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn a_max_potion_does_not_cure_burn() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1).status(Status::Burn))
        .trainer(trainer::CAL)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn a_full_restore_also_cures_burn() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1).status(Status::Burn))
        .trainer(trainer::RED)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn one_use_leaves_a_second_full_restore() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1))
        .trainer(trainer::RED)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?, [item::NO_ITEM, item::FULL_RESTORE]);
    Ok(())
}
