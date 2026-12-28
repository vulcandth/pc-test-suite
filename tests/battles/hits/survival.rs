use super::*;
use ability::{ROCK_HEAD, STURDY};
use item::{FOCUS_BAND, FOCUS_SASH, NO_ITEM};

fn holder(ability: Ability, held: Item) -> Mon {
    mon(ONIX, [SPLASH, ENDURE, PROTECT])
        .level(5)
        .ability(ability)
        .item(held)
}

// Each kick can knock out the holder at full HP.
fn kicks(b: &mut Battle, side: Side, action: Move) -> Result<Turn> {
    match side {
        Player => b.accuracy_roll(Opponent, 0).turn(action, DOUBLE_KICK),
        Opponent => b.accuracy_roll(Player, 0).turn(DOUBLE_KICK, action),
    }
}

fn ready(side: Side, holder: Mon) -> Result<Battle> {
    let user = mon(MEW, [DOUBLE_KICK]);
    match side {
        Player => Battle::new(holder, user),
        Opponent => Battle::new(user, holder),
    }
}

fn second(side: Side, ability: Ability, held: Item, first: Survival) -> Result<()> {
    let mut b = ready(side, holder(ability, held))?;
    let t = kicks(&mut b, side, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    let a = t.hits[0];
    let z = t.hits[1];
    assert_eq!(a.survival, Some(first));
    assert_eq!(a.hp_after, 1);
    assert_eq!(z.survival, None);
    assert_eq!((z.hp_before, z.hp_after), (1, 0));
    assert!(t.after.active(side).fainted());
    assert_eq!(t.after.active(side).item, NO_ITEM);
    Ok(())
}

fn endure(side: Side, ability: Ability, held: Item) -> Result<()> {
    let mut b = ready(side, holder(ability, held))?;
    let t = kicks(&mut b, side, ENDURE)?;
    assert_eq!(t.hits.len(), 2);
    for hit in &t.hits {
        assert_eq!(hit.survival, Some(Survival::Endure));
        assert_eq!(hit.hp_after, 1);
    }
    assert_eq!(t.hits[1].damage(), 0);
    assert_eq!(t.after.active(side).item, held);
    Ok(())
}

#[test]
fn player_sturdy_saves_only_the_first_kick() -> Result<()> {
    second(Player, STURDY, NO_ITEM, Survival::Sturdy)
}

#[test]
fn player_focus_sash_saves_only_the_first_kick() -> Result<()> {
    second(Player, ROCK_HEAD, FOCUS_SASH, Survival::FocusSash)
}

#[test]
fn player_endure_saves_both_kicks() -> Result<()> {
    endure(Player, ROCK_HEAD, NO_ITEM)
}

#[test]
fn player_endure_keeps_the_sash_for_both_kicks() -> Result<()> {
    endure(Player, ROCK_HEAD, FOCUS_SASH)
}

#[test]
fn player_endure_precedes_sturdy_on_both_kicks() -> Result<()> {
    endure(Player, STURDY, NO_ITEM)
}

#[test]
fn opponent_sturdy_saves_only_the_first_kick() -> Result<()> {
    second(Opponent, STURDY, NO_ITEM, Survival::Sturdy)
}

#[test]
fn opponent_focus_sash_saves_only_the_first_kick() -> Result<()> {
    second(Opponent, ROCK_HEAD, FOCUS_SASH, Survival::FocusSash)
}

#[test]
fn opponent_endure_saves_both_kicks() -> Result<()> {
    endure(Opponent, ROCK_HEAD, NO_ITEM)
}

#[test]
fn opponent_endure_keeps_the_sash_for_both_kicks() -> Result<()> {
    endure(Opponent, ROCK_HEAD, FOCUS_SASH)
}

#[test]
fn opponent_endure_precedes_sturdy_on_both_kicks() -> Result<()> {
    endure(Opponent, STURDY, NO_ITEM)
}

fn band(side: Side, bytes: &[u8], hp: u16) -> Result<()> {
    let mut b = ready(side, holder(ROCK_HEAD, FOCUS_BAND))?;
    for _ in bytes {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    b.rolls(bytes.iter().copied());
    let t = kicks(&mut b, side, SPLASH)?;
    assert_eq!(t.hits.len(), bytes.len());
    for (hit, byte) in t.hits.iter().zip(bytes) {
        assert_eq!(hit.survival, (*byte == 29).then_some(Survival::FocusBand));
    }
    assert_eq!(t.after.active(side).hp, hp);
    assert_eq!(t.after.active(side).item, FOCUS_BAND);
    Ok(())
}

#[test]
fn player_focus_band_can_survive_both_kicks() -> Result<()> {
    band(Player, &[29, 29], 1)
}

#[test]
fn player_focus_band_can_fail_on_the_second_kick() -> Result<()> {
    band(Player, &[29, 30], 0)
}

#[test]
fn player_focus_band_can_fail_on_the_first_kick() -> Result<()> {
    band(Player, &[30], 0)
}

#[test]
fn opponent_focus_band_can_survive_both_kicks() -> Result<()> {
    band(Opponent, &[29, 29], 1)
}

#[test]
fn opponent_focus_band_can_fail_on_the_second_kick() -> Result<()> {
    band(Opponent, &[29, 30], 0)
}

#[test]
fn opponent_focus_band_can_fail_on_the_first_kick() -> Result<()> {
    band(Opponent, &[30], 0)
}

#[test]
fn a_knockout_stops_the_second_kick() -> Result<()> {
    let mut b = ready(Player, holder(ROCK_HEAD, NO_ITEM))?;
    let t = kicks(&mut b, Player, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].survival, None);
    assert_eq!(t.hits[0].hp_after, 0);
    Ok(())
}

#[test]
fn protect_stops_both_kicks() -> Result<()> {
    let mut b = ready(Player, holder(ROCK_HEAD, NO_ITEM))?;
    let t = b.turn(PROTECT, DOUBLE_KICK)?;
    assert!(t.hits.is_empty());
    assert_eq!(t.after.player.hp, t.before.player.hp);
    Ok(())
}

#[test]
fn affection_can_save_both_kicks() -> Result<()> {
    let mut b = Battle::builder(
        holder(ROCK_HEAD, NO_ITEM).happiness(180),
        mon(MEW, [DOUBLE_KICK]),
    )
    .affection(true)
    .start()?;
    b.roll_in(20, 1).roll_in(20, 1);
    let t = kicks(&mut b, Player, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    assert!(
        t.hits
            .iter()
            .all(|hit| hit.survival == Some(Survival::Affection))
    );
    assert_eq!(t.after.player.hp, 1);
    Ok(())
}

#[test]
fn affection_can_fail_on_the_second_kick() -> Result<()> {
    let mut b = Battle::builder(
        holder(ROCK_HEAD, NO_ITEM).happiness(180),
        mon(MEW, [DOUBLE_KICK]),
    )
    .affection(true)
    .start()?;
    b.roll_in(20, 1).roll_in(20, 2);
    let t = kicks(&mut b, Player, SPLASH)?;
    assert_eq!(t.hits[0].survival, Some(Survival::Affection));
    assert_eq!(t.hits[1].survival, None);
    assert!(t.after.player.fainted());
    Ok(())
}
