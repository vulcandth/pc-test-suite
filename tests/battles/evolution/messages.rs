use super::*;

#[test]
fn evolution_precedes_the_replacement_message() -> Result<()> {
    let mut b = trainer(bulbasaur(), DuringBattle).start()?;
    knockout(&mut b)?;
    b.messages().assert_order(&[
        "What? Bulbasaur is evolving!",
        "evolved into Ivysaur!",
        "sent out Magikarp!",
    ]);
    Ok(())
}

#[test]
fn deferred_evolution_has_no_message_between_opponents() -> Result<()> {
    let mut b = trainer(bulbasaur(), AfterBattle).start()?;
    knockout(&mut b)?;
    b.messages().assert_absent("evolving");
    Ok(())
}

#[test]
fn deferred_evolution_follows_the_victory_message() -> Result<()> {
    let mut b = trainer(bulbasaur(), AfterBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    b.messages()
        .assert_order(&["was defeated!", "evolved into Ivysaur!"]);
    Ok(())
}

#[test]
fn the_battle_exit_does_not_announce_a_completed_evolution_again() -> Result<()> {
    let mut b = trainer(bulbasaur(), DuringBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    b.messages().assert_absent("evolved into");
    Ok(())
}

#[test]
fn everstone_prevents_the_evolution_message() -> Result<()> {
    let mut b = trainer(bulbasaur().item(item::EVERSTONE), DuringBattle).start()?;
    knockout(&mut b)?;
    b.messages().assert_absent("evolving");
    Ok(())
}

#[test]
fn one_evolution_has_one_congratulation() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), DuringBattle).start()?;
    knockout(&mut b)?;
    let count = b
        .messages()
        .as_slice()
        .iter()
        .filter(|s| *s == "Congratulations! Your Seadra")
        .count();
    assert_eq!(count, 1);
    Ok(())
}

#[test]
fn the_level_message_has_the_new_level() -> Result<()> {
    let mut b = trainer(bulbasaur(), DuringBattle).start()?;
    knockout(&mut b)?;
    b.messages().assert_has("Bulbasaur grew to level 16!");
    Ok(())
}

#[test]
fn no_level_message_without_experience() -> Result<()> {
    let mut b = Battle::new(bulbasaur(), [target(), target()])?;
    knockout(&mut b)?;
    b.messages().assert_absent("grew to level");
    Ok(())
}
