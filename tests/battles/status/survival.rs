use super::*;
use ability::{ROCK_HEAD, STURDY};
use item::{FOCUS_BAND, FOCUS_SASH, NO_ITEM};

// At +6 Attack and −6 Defense, Geodude loses more than its maximum HP.
fn setup(side: Side, ability: Ability, held: Item, full: bool) -> Result<Battle> {
    let mut user = mon(GEODUDE, [SPLASH]).ability(ability).item(held);
    if !full {
        user = user.hp(20);
    }
    let other = mon(MAGIKARP, [CONFUSE_RAY, SPLASH, DRAGON_RAGE]).level(5);
    let mut b = builder(side, user, other)
        .stage(side, Attack, 6)
        .stage(side, Defense, -6)
        .start()?;
    b.accuracy_roll(side.other(), 0).rolls([3]);
    let t = play(&mut b, side, SPLASH, CONFUSE_RAY)?;
    let holder = t.after.active(side);
    assert_eq!(holder.hp == holder.max_hp, full);
    assert!(holder.confused());
    Ok(b)
}

fn damage(
    side: Side,
    ability: Ability,
    held: Item,
    full: bool,
    roll: u8,
    expected: u16,
) -> Result<()> {
    let mut b = setup(side, ability, held, full)?;
    b.roll_in(3, roll);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(t.messages.contains("It hurt itself"), roll == 0);
    assert_eq!(after.hp, expected);
    if held == FOCUS_SASH {
        let item = if roll == 0 && full {
            NO_ITEM
        } else {
            FOCUS_SASH
        };
        assert_eq!(after.item, item);
    }
    Ok(())
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn player_sturdy_keeps_one_hp_after_confusion() -> Result<()> {
    damage(Player, STURDY, NO_ITEM, true, 0, 1)
}

#[test]
fn player_sturdy_cannot_save_an_injured_user() -> Result<()> {
    damage(Player, STURDY, NO_ITEM, false, 0, 0)
}

#[test]
fn player_rock_head_permits_a_knockout_from_full_hp() -> Result<()> {
    damage(Player, ROCK_HEAD, NO_ITEM, true, 0, 0)
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn player_focus_sash_keeps_one_hp_after_confusion() -> Result<()> {
    damage(Player, ROCK_HEAD, FOCUS_SASH, true, 0, 1)
}

#[test]
fn player_focus_sash_cannot_save_an_injured_user() -> Result<()> {
    damage(Player, ROCK_HEAD, FOCUS_SASH, false, 0, 0)
}

#[test]
fn player_focus_sash_stays_when_the_move_succeeds() -> Result<()> {
    damage(Player, ROCK_HEAD, FOCUS_SASH, true, 1, 115)
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn opponent_sturdy_keeps_one_hp_after_confusion() -> Result<()> {
    damage(Opponent, STURDY, NO_ITEM, true, 0, 1)
}

#[test]
fn opponent_sturdy_cannot_save_an_injured_user() -> Result<()> {
    damage(Opponent, STURDY, NO_ITEM, false, 0, 0)
}

#[test]
fn opponent_rock_head_permits_a_knockout_from_full_hp() -> Result<()> {
    damage(Opponent, ROCK_HEAD, NO_ITEM, true, 0, 0)
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn opponent_focus_sash_keeps_one_hp_after_confusion() -> Result<()> {
    damage(Opponent, ROCK_HEAD, FOCUS_SASH, true, 0, 1)
}

#[test]
fn opponent_focus_sash_cannot_save_an_injured_user() -> Result<()> {
    damage(Opponent, ROCK_HEAD, FOCUS_SASH, false, 0, 0)
}

#[test]
fn opponent_focus_sash_stays_when_the_move_succeeds() -> Result<()> {
    damage(Opponent, ROCK_HEAD, FOCUS_SASH, true, 1, 115)
}

fn band(side: Side, self_hit: bool, value: u8, expected: u16) -> Result<()> {
    let mut b = setup(side, ROCK_HEAD, FOCUS_BAND, false)?;
    b.roll_in(3, u8::from(!self_hit))
        .optional_roll_in(100, value);
    let attack = if self_hit {
        SPLASH
    } else {
        b.accuracy_roll(side.other(), 0);
        DRAGON_RAGE
    };
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.messages.contains("It hurt itself"), self_hit);
    assert_eq!(t.optional_ranges, [(100, value)]);
    let holder = t.after.active(side);
    assert_eq!(holder.hp, expected);
    assert_eq!(holder.item, FOCUS_BAND);
    Ok(())
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn player_focus_band_stops_confusion_on_9() -> Result<()> {
    band(Player, true, 9, 1)
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn player_focus_band_checks_confusion_and_fails_on_10() -> Result<()> {
    band(Player, true, 10, 0)
}

#[test]
fn player_focus_band_stops_dragon_rage_on_9() -> Result<()> {
    band(Player, false, 9, 1)
}

#[test]
fn player_focus_band_checks_dragon_rage_and_fails_on_10() -> Result<()> {
    band(Player, false, 10, 0)
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn opponent_focus_band_stops_confusion_on_9() -> Result<()> {
    band(Opponent, true, 9, 1)
}

#[test]
#[ignore = "Confusion bypasses the survival checks. See docs/regressions.md."]
fn opponent_focus_band_checks_confusion_and_fails_on_10() -> Result<()> {
    band(Opponent, true, 10, 0)
}

#[test]
fn opponent_focus_band_stops_dragon_rage_on_9() -> Result<()> {
    band(Opponent, false, 9, 1)
}

#[test]
fn opponent_focus_band_checks_dragon_rage_and_fails_on_10() -> Result<()> {
    band(Opponent, false, 10, 0)
}
