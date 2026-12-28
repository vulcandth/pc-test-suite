use pc_test_suite::prelude::*;

const QUESTION: &str = "Use next Pokémon?";

fn team(hp: u16) -> [Mon; 3] {
    [
        mon(MEW, [SPLASH]).hp(hp),
        mon(EEVEE, [SPLASH]),
        mon(MAGIKARP, [TACKLE]),
    ]
}

fn wild(hp: u16) -> Result<Battle> {
    Battle::wild(team(hp), mon(SNORLAX, [DRAGON_RAGE]))
}

fn slow() -> Result<Battle> {
    Battle::wild(
        [
            mon(SNORLAX, [SPLASH]).hp(40),
            mon(EEVEE, [SPLASH]),
            mon(MAGIKARP, [TACKLE]),
        ],
        mon(JOLTEON, [DRAGON_RAGE]),
    )
}

#[test]
fn the_question_follows_a_knockout() -> Result<()> {
    let mut b = wild(40)?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages
        .assert_order(&["Mew fainted!", QUESTION, "Go! Eevee!"]);
    Ok(())
}

#[test]
fn a_survivor_gets_no_question() -> Result<()> {
    let mut b = wild(41)?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_absent(QUESTION);
    assert_eq!(t.after.player.hp, 1);
    Ok(())
}

#[test]
fn a_trainer_battle_skips_the_question() -> Result<()> {
    let mut b = Battle::new(team(40), mon(SNORLAX, [DRAGON_RAGE]))?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_absent(QUESTION);
    assert_eq!(t.after.player.slot, 2);
    Ok(())
}

#[test]
fn no_reserve_means_no_question() -> Result<()> {
    let mut b = Battle::wild(mon(MEW, [SPLASH]).hp(40), mon(SNORLAX, [DRAGON_RAGE]))?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_absent(QUESTION);
    assert_eq!(t.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn yes_uses_the_specified_slot() -> Result<()> {
    let mut b = wild(40)?;
    let t = b.use_next(3).turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_order(&[QUESTION, "Go! Magikarp!"]);
    assert_eq!(t.after.player.slot, 3);
    Ok(())
}

#[test]
fn no_allows_the_faster_player_to_escape() -> Result<()> {
    let mut b = wild(40)?;
    let t = b.escape_on_faint().turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_order(&[QUESTION, "Got away safely!"]);
    assert_eq!(t.after.outcome, Outcome::Escaped);
    b.finish()?;
    assert!(b.party(Player, 1)?.fainted());
    Ok(())
}

#[test]
fn no_cannot_end_a_trap_battle() -> Result<()> {
    let mut b = Battle::builder(team(40), mon(SNORLAX, [DRAGON_RAGE]))
        .wild_kind(WildKind::Trap)
        .start()?;
    let t = b.escape_on_faint().turn(SPLASH, DRAGON_RAGE)?;
    t.messages
        .assert_order(&[QUESTION, "Can't escape!", "Go! Eevee!"]);
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_slow_player_can_escape_on_a_low_roll() -> Result<()> {
    let mut b = slow()?;
    let t = b
        .escape_roll(0)
        .escape_on_faint()
        .turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    t.messages.assert_absent("Go!");
    Ok(())
}

#[test]
fn a_failed_escape_requires_a_reserve() -> Result<()> {
    let mut b = slow()?;
    let t = b
        .escape_roll(255)
        .escape_on_faint()
        .send_in(Player, 3)
        .turn(SPLASH, DRAGON_RAGE)?;
    t.messages
        .assert_order(&[QUESTION, "Can't escape!", "Go! Magikarp!"]);
    assert_eq!(t.after.player.slot, 3);
    Ok(())
}

#[test]
fn a_reserve_can_act_after_a_failed_escape() -> Result<()> {
    let mut b = slow()?;
    b.escape_roll(255)
        .escape_on_faint()
        .turn(SPLASH, DRAGON_RAGE)?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_has("Eevee used Splash!");
    Ok(())
}

#[test]
fn a_poison_knockout_also_gives_a_choice() -> Result<()> {
    let mut b = Battle::wild(
        [
            mon(MEW, [SPLASH]).hp(1).status(Status::Poison),
            mon(EEVEE, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.use_next(2).turn(SPLASH, SPLASH)?;
    t.messages
        .assert_order(&["hurt by poison", "fainted!", QUESTION, "Go! Eevee!"]);
    Ok(())
}

#[test]
fn poison_cannot_give_a_choice_after_a_win() -> Result<()> {
    let mut b = Battle::wild(
        [
            mon(MEW, [DRAGON_RAGE]).hp(1).status(Status::Poison),
            mon(EEVEE, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]).hp(40),
    )?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    t.messages.assert_absent(QUESTION);
    assert_eq!(t.after.outcome, Outcome::Won);
    Ok(())
}
