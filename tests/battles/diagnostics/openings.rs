use super::{failed_probe, read_image};
use pc_test_suite::{Rom, prelude::*};
use std::{fs, path::PathBuf, time::UNIX_EPOCH};

fn plan() -> BattleBuilder {
    Battle::builder(
        mon(EEVEE, [TACKLE]),
        mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE),
    )
    .seed(0x3210_7856)
}

fn snapshot(battle: &Battle) -> Result<Vec<u8>> {
    Ok(battle.emulator().gb.save_state_at(UNIX_EPOCH)?)
}

#[test]
fn an_identical_opening_preserves_the_complete_machine_state() -> Result<()> {
    let fresh = plan().rom(Rom::configured()?).start()?;
    let _ = plan().start()?;
    let repeated = plan().start()?;
    assert!(snapshot(&fresh)? == snapshot(&repeated)?);
    Ok(())
}

#[test]
fn an_identical_opening_gives_the_same_first_turn() -> Result<()> {
    let mut fresh = plan().rom(Rom::configured()?).start()?;
    fresh.turn(TACKLE, SPLASH)?;
    let _ = plan().start()?;
    let mut repeated = plan().start()?;
    repeated.turn(TACKLE, SPLASH)?;
    assert!(snapshot(&fresh)? == snapshot(&repeated)?);
    assert_eq!(fresh.transcript(), repeated.transcript());
    Ok(())
}

#[test]
fn a_later_battle_does_not_inherit_the_first_turn() -> Result<()> {
    let mut first = plan().start()?;
    let initial = snapshot(&first)?;
    first.turn(TACKLE, SPLASH)?;
    assert!(initial != snapshot(&first)?);
    assert!(initial == snapshot(&plan().start()?)?);
    Ok(())
}

#[test]
fn a_different_seed_changes_the_random_state() -> Result<()> {
    let first = plan().start()?;
    let second = plan().seed(0x3210_7857).start()?;
    assert_ne!(
        first.emulator().read::<4>("wRNGState")?,
        second.emulator().read::<4>("wRNGState")?
    );
    Ok(())
}

#[test]
fn a_different_ability_option_changes_the_entry_effect() -> Result<()> {
    assert_eq!(plan().start()?.player().stage(Attack), -1);
    assert_eq!(plan().abilities(false).start()?.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn an_initial_stage_applies_to_only_one_battle() -> Result<()> {
    assert_eq!(
        plan()
            .stage(Player, Attack, 2)
            .start()?
            .player()
            .stage(Attack),
        2
    );
    assert_eq!(plan().start()?.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn a_different_reserve_selection_changes_the_first_active_slot() -> Result<()> {
    let team = [
        mon(TENTACOOL, [SPLASH])
            .ability(ability::LIQUID_OOZE)
            .item(item::EJECT_PACK),
        mon(MAGIKARP, [SPLASH]),
        mon(EEVEE, [SPLASH]),
    ];
    let foe = mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE);
    let opening = Battle::builder(team, foe);
    assert_eq!(opening.clone().send_in(Player, 2).start()?.player().slot, 2);
    assert_eq!(opening.send_in(Player, 3).start()?.player().slot, 3);
    Ok(())
}

fn report() -> Result<PathBuf> {
    failed_probe("opening report", |root| {
        let _battle = plan().artifacts(root).start()?;
        panic!("opening report");
    })
}

#[test]
fn a_repeated_opening_keeps_the_messages_and_images_in_its_own_report() -> Result<()> {
    let first = report()?;
    let second = report()?;
    assert_ne!(first, second);
    let messages = fs::read_to_string(first.join("messages.txt"))?;
    assert!(messages.contains("Intimidate"));
    assert_eq!(messages, fs::read_to_string(second.join("messages.txt"))?);
    for file in ["failure.png", "settled.png", "message-01.png"] {
        assert!(
            read_image(&first.join(file))? == read_image(&second.join(file))?,
            "{file}"
        );
    }
    Ok(())
}
