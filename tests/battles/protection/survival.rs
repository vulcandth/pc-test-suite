use super::*;
use ability::{MOLD_BREAKER, MOXIE, ROCK_HEAD, STURDY};
use item::{FOCUS_BAND, FOCUS_SASH, NO_ITEM};

fn onix(defense: Ability, item: Item) -> Mon {
    mon(ONIX, [SPLASH, ENDURE])
        .level(5)
        .ability(defense)
        .item(item)
}

// Dragon Rage removes 40 HP. This Onix has less than 40 HP at full health.
fn fight(side: Side, holder: Mon, attack: Ability, action: Move) -> Result<Battle> {
    let attacker = mon(GYARADOS, [DRAGON_RAGE]).ability(attack);
    let mut b = match side {
        Player => Battle::new(holder, attacker)?,
        Opponent => Battle::new(attacker, holder)?,
    };
    let target = b.state().active(side);
    assert!(target.max_hp < 40);
    let band = target.item == FOCUS_BAND;
    let saved = action == ENDURE
        || (target.ability == STURDY && target.hp == target.max_hp && attack != MOLD_BREAKER);
    if band {
        b.accuracy_roll(side.other(), 0);
        if saved {
            b.optional_roll_in(100, 9);
        } else {
            b.roll_in(100, 10);
        }
    }
    let t = match side {
        Player => b.turn(action, DRAGON_RAGE)?,
        Opponent => b.turn(DRAGON_RAGE, action)?,
    };
    if band {
        assert!(t.optional_ranges.is_empty());
        assert_eq!(t.after.active(side).item, FOCUS_BAND);
    }
    Ok(b)
}

fn sash(side: Side, defense: Ability, attack: Ability, expected: Item) -> Result<()> {
    let b = fight(side, onix(defense, FOCUS_SASH), attack, SPLASH)?;
    let target = b.state().active(side);
    assert_eq!(target.hp, 1);
    assert_eq!(target.item, expected);
    Ok(())
}

#[test]
fn player_sturdy_preserves_the_sash() -> Result<()> {
    sash(Player, STURDY, MOXIE, FOCUS_SASH)
}

#[test]
fn player_rock_head_holder_uses_the_sash() -> Result<()> {
    sash(Player, ROCK_HEAD, MOXIE, NO_ITEM)
}

#[test]
fn player_mold_breaker_makes_the_holder_use_the_sash() -> Result<()> {
    sash(Player, STURDY, MOLD_BREAKER, NO_ITEM)
}

#[test]
fn player_mold_breaker_does_not_disable_the_sash() -> Result<()> {
    sash(Player, ROCK_HEAD, MOLD_BREAKER, NO_ITEM)
}

#[test]
fn opponent_sturdy_preserves_the_sash() -> Result<()> {
    sash(Opponent, STURDY, MOXIE, FOCUS_SASH)
}

#[test]
fn opponent_rock_head_holder_uses_the_sash() -> Result<()> {
    sash(Opponent, ROCK_HEAD, MOXIE, NO_ITEM)
}

#[test]
fn opponent_mold_breaker_makes_the_holder_use_the_sash() -> Result<()> {
    sash(Opponent, STURDY, MOLD_BREAKER, NO_ITEM)
}

#[test]
fn opponent_mold_breaker_does_not_disable_the_sash() -> Result<()> {
    sash(Opponent, ROCK_HEAD, MOLD_BREAKER, NO_ITEM)
}

fn band(side: Side, defense: Ability, attack: Ability, expected: u16) -> Result<()> {
    let b = fight(side, onix(defense, FOCUS_BAND), attack, SPLASH)?;
    let target = b.state().active(side);
    assert_eq!(target.hp, expected);
    if expected == 1 {
        b.messages().assert_contains("endured the hit!");
        b.messages().assert_absent("hung on with");
    }
    Ok(())
}

#[test]
fn player_sturdy_saves_the_band_holder() -> Result<()> {
    band(Player, STURDY, MOXIE, 1)
}

#[test]
fn player_focus_band_can_fail_without_sturdy() -> Result<()> {
    band(Player, ROCK_HEAD, MOXIE, 0)
}

#[test]
fn player_focus_band_can_fail_against_mold_breaker() -> Result<()> {
    band(Player, STURDY, MOLD_BREAKER, 0)
}

#[test]
fn opponent_sturdy_saves_the_band_holder() -> Result<()> {
    band(Opponent, STURDY, MOXIE, 1)
}

#[test]
fn opponent_focus_band_can_fail_without_sturdy() -> Result<()> {
    band(Opponent, ROCK_HEAD, MOXIE, 0)
}

#[test]
fn opponent_focus_band_can_fail_against_mold_breaker() -> Result<()> {
    band(Opponent, STURDY, MOLD_BREAKER, 0)
}

fn unassisted(side: Side, defense: Ability, attack: Ability, expected: u16) -> Result<()> {
    let b = fight(side, onix(defense, NO_ITEM), attack, SPLASH)?;
    assert_eq!(b.state().active(side).hp, expected);
    Ok(())
}

#[test]
fn player_sturdy_works_without_an_item() -> Result<()> {
    unassisted(Player, STURDY, MOXIE, 1)
}

#[test]
fn player_mold_breaker_bypasses_sturdy() -> Result<()> {
    unassisted(Player, STURDY, MOLD_BREAKER, 0)
}

#[test]
fn player_rock_head_cannot_save_the_holder() -> Result<()> {
    unassisted(Player, ROCK_HEAD, MOXIE, 0)
}

#[test]
fn opponent_sturdy_works_without_an_item() -> Result<()> {
    unassisted(Opponent, STURDY, MOXIE, 1)
}

#[test]
fn opponent_mold_breaker_bypasses_sturdy() -> Result<()> {
    unassisted(Opponent, STURDY, MOLD_BREAKER, 0)
}

#[test]
fn opponent_rock_head_cannot_save_the_holder() -> Result<()> {
    unassisted(Opponent, ROCK_HEAD, MOXIE, 0)
}

fn endure(side: Side, ability: Ability, item: Item, attack: Ability) -> Result<()> {
    let b = fight(side, onix(ability, item), attack, ENDURE)?;
    let target = b.state().active(side);
    assert_eq!(target.hp, 1);
    assert_eq!(target.item, item);
    b.messages().assert_contains("braced itself!");
    b.messages().assert_contains("endured the hit!");
    b.messages().assert_absent("hung on with");
    Ok(())
}

#[test]
fn player_endure_preserves_the_sash() -> Result<()> {
    endure(Player, ROCK_HEAD, FOCUS_SASH, MOXIE)
}

#[test]
fn player_endure_precedes_the_band() -> Result<()> {
    endure(Player, ROCK_HEAD, FOCUS_BAND, MOXIE)
}

#[test]
fn player_endure_precedes_both_sturdy_and_the_sash() -> Result<()> {
    endure(Player, STURDY, FOCUS_SASH, MOXIE)
}

#[test]
fn player_mold_breaker_cannot_bypass_endure() -> Result<()> {
    endure(Player, STURDY, NO_ITEM, MOLD_BREAKER)
}

#[test]
fn opponent_endure_preserves_the_sash() -> Result<()> {
    endure(Opponent, ROCK_HEAD, FOCUS_SASH, MOXIE)
}

#[test]
fn opponent_endure_precedes_the_band() -> Result<()> {
    endure(Opponent, ROCK_HEAD, FOCUS_BAND, MOXIE)
}

#[test]
fn opponent_endure_precedes_both_sturdy_and_the_sash() -> Result<()> {
    endure(Opponent, STURDY, FOCUS_SASH, MOXIE)
}

#[test]
fn opponent_mold_breaker_cannot_bypass_endure() -> Result<()> {
    endure(Opponent, STURDY, NO_ITEM, MOLD_BREAKER)
}

fn reduced(defense: Ability, item: Item, move_used: Move, expected: u16) -> Result<()> {
    let b = fight(Player, onix(defense, item).hp(2), MOXIE, move_used)?;
    assert_eq!(b.player().hp, expected);
    assert_eq!(b.player().item, item);
    Ok(())
}

#[test]
fn sturdy_requires_full_hp() -> Result<()> {
    reduced(STURDY, NO_ITEM, SPLASH, 0)
}

#[test]
fn endure_still_works_below_full_hp_with_sturdy() -> Result<()> {
    reduced(STURDY, NO_ITEM, ENDURE, 1)
}

#[test]
fn a_damaged_holder_keeps_the_unused_sash() -> Result<()> {
    reduced(ROCK_HEAD, FOCUS_SASH, SPLASH, 0)
}

#[test]
fn endure_preserves_the_sash_below_full_hp() -> Result<()> {
    reduced(ROCK_HEAD, FOCUS_SASH, ENDURE, 1)
}

fn affection_roll(
    defense: Ability,
    item: Item,
    action: Move,
    affection_roll: Option<u8>,
    band_roll: Option<u8>,
) -> Result<Battle> {
    let mut b = Battle::builder(onix(defense, item).happiness(180), mon(MEW, [DRAGON_RAGE]))
        .affection(true)
        .start()?;
    b.accuracy_roll(Opponent, 0);
    // A previous effect can prevent the game from requesting a roll.
    if let Some(value) = affection_roll {
        b.optional_roll_in(20, value);
    }
    if let Some(value) = band_roll {
        b.optional_roll_in(100, value);
    }
    b.turn(action, DRAGON_RAGE)?;
    Ok(b)
}

fn affection(action: Move, roll: Option<u8>, item: Item) -> Result<Battle> {
    affection_roll(ROCK_HEAD, item, action, roll, None)
}

fn check_sash_before_affection(roll: u8) -> Result<()> {
    let b = affection(SPLASH, Some(roll), FOCUS_SASH)?;
    assert_eq!(b.player().hp, 1);
    assert_eq!(b.player().item, NO_ITEM);
    b.messages().assert_has("Onix hung on with Focus Sash!");
    b.messages().assert_absent("toughed it out");
    Ok(())
}

#[test]
#[ignore = "Affection takes priority over the normal survival effect. See docs/regressions.md."]
fn focus_sash_precedes_a_successful_affection_roll() -> Result<()> {
    check_sash_before_affection(1)
}

#[test]
fn focus_sash_saves_on_a_failed_affection_roll() -> Result<()> {
    check_sash_before_affection(2)
}

fn check_sturdy_before_affection(roll: u8) -> Result<()> {
    let b = affection_roll(STURDY, NO_ITEM, SPLASH, Some(roll), None)?;
    assert_eq!(b.player().hp, 1);
    b.messages().assert_has("Onix endured the hit!");
    b.messages().assert_absent("toughed it out");
    Ok(())
}

#[test]
#[ignore = "Affection takes priority over the normal survival effect. See docs/regressions.md."]
fn sturdy_precedes_a_successful_affection_roll() -> Result<()> {
    check_sturdy_before_affection(1)
}

#[test]
fn sturdy_saves_on_a_failed_affection_roll() -> Result<()> {
    check_sturdy_before_affection(2)
}

fn check_band_before_affection(roll: u8) -> Result<()> {
    let b = affection_roll(ROCK_HEAD, FOCUS_BAND, SPLASH, Some(roll), Some(9))?;
    assert_eq!(b.player().hp, 1);
    assert_eq!(b.player().item, FOCUS_BAND);
    b.messages().assert_has("Onix hung on with Focus Band!");
    b.messages().assert_absent("toughed it out");
    Ok(())
}

#[test]
#[ignore = "Affection takes priority over the normal survival effect. See docs/regressions.md."]
fn focus_band_precedes_a_successful_affection_roll() -> Result<()> {
    check_band_before_affection(1)
}

#[test]
fn focus_band_saves_on_a_failed_affection_roll() -> Result<()> {
    check_band_before_affection(2)
}

#[test]
fn affection_can_save_after_a_failed_band_roll() -> Result<()> {
    let b = affection_roll(ROCK_HEAD, FOCUS_BAND, SPLASH, Some(1), Some(10))?;
    assert_eq!(b.player().hp, 1);
    assert_eq!(b.player().item, FOCUS_BAND);
    b.messages().assert_contains("toughed it out");
    b.messages().assert_absent("hung on with");
    Ok(())
}

#[test]
fn a_failed_band_and_a_failed_affection_roll_allow_a_knockout() -> Result<()> {
    let b = affection_roll(ROCK_HEAD, FOCUS_BAND, SPLASH, Some(2), Some(10))?;
    assert!(b.player().fainted());
    assert_eq!(b.player().item, FOCUS_BAND);
    b.messages().assert_absent("toughed it out");
    b.messages().assert_absent("hung on with");
    Ok(())
}

#[test]
fn affection_can_save_a_user_with_no_item() -> Result<()> {
    let b = affection(SPLASH, Some(1), NO_ITEM)?;
    assert_eq!(b.player().hp, 1);
    b.messages().assert_contains("toughed it out");
    Ok(())
}

#[test]
fn the_same_user_can_faint_if_the_check_fails() -> Result<()> {
    let b = affection(SPLASH, Some(2), NO_ITEM)?;
    assert!(b.player().fainted());
    b.messages().assert_absent("toughed it out");
    Ok(())
}

#[test]
fn endure_precedes_affection() -> Result<()> {
    let b = affection(ENDURE, None, FOCUS_SASH)?;
    assert_eq!(b.player().hp, 1);
    assert_eq!(b.player().item, FOCUS_SASH);
    b.messages().assert_contains("endured the hit!");
    b.messages().assert_absent("toughed it out");
    Ok(())
}

#[test]
fn the_sash_message_names_the_item() -> Result<()> {
    let b = fight(Player, onix(ROCK_HEAD, FOCUS_SASH), MOXIE, SPLASH)?;
    b.messages().assert_has("Onix hung on with Focus Sash!");
    b.messages().assert_absent("endured the hit!");
    Ok(())
}

#[test]
fn the_sturdy_message_confirms_survival() -> Result<()> {
    let b = fight(Player, onix(STURDY, NO_ITEM), MOXIE, SPLASH)?;
    b.messages().assert_has("Onix endured the hit!");
    b.messages().assert_absent("hung on with");
    Ok(())
}

// Sturdy cannot prevent a knockout at 2 HP. The game must still check the band.
fn damaged_band(side: Side, roll: u8, expected: u16) -> Result<()> {
    let holder = onix(STURDY, FOCUS_BAND).hp(2);
    let foe = mon(GYARADOS, [DRAGON_RAGE]).ability(MOXIE);
    let mut b = match side {
        Player => Battle::new(holder, foe)?,
        Opponent => Battle::new(foe, holder)?,
    };
    b.roll_in(100, roll);
    let t = match side {
        Player => b.accuracy_roll(Opponent, 0).turn(SPLASH, DRAGON_RAGE)?,
        Opponent => b.accuracy_roll(Player, 0).turn(DRAGON_RAGE, SPLASH)?,
    };
    assert_eq!(t.after.active(side).hp, expected);
    assert_eq!(t.after.active(side).item, FOCUS_BAND);
    assert_eq!(
        t.messages.contains("hung on with Focus Band!"),
        expected == 1
    );
    t.messages.assert_absent("endured the hit!");
    Ok(())
}

#[test]
fn player_injured_sturdy_holder_survives_with_the_band() -> Result<()> {
    damaged_band(Player, 9, 1)
}

#[test]
fn player_injured_sturdy_holder_can_faint_with_the_band() -> Result<()> {
    damaged_band(Player, 10, 0)
}

#[test]
fn opponent_injured_sturdy_holder_survives_with_the_band() -> Result<()> {
    damaged_band(Opponent, 9, 1)
}

#[test]
fn opponent_injured_sturdy_holder_can_faint_with_the_band() -> Result<()> {
    damaged_band(Opponent, 10, 0)
}
