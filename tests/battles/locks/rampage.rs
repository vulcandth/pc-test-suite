use super::*;
use ability::{NO_GUARD, OWN_TEMPO, TECHNICIAN};
use item::{LUM_BERRY, NO_ITEM, PERSIM_BERRY};

fn start(side: Side, movement: Move, duration: u8) -> Result<Battle> {
    let team = [
        mon(MACHOP, [SPLASH, movement])
            .ability(NO_GUARD)
            .level(25)
            .pp(movement, 1),
        mon(EEVEE, [SPLASH]),
    ];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH, PROTECT]))?;
    b.rolls([duration - 2]);
    let first = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(first.hits.len(), 1);
    let user = first.after.active(side);
    assert!(user.rampaging());
    assert_eq!(user.rampage_turns(), duration - 1);
    assert!(!user.confused());
    assert_eq!(user.pp(movement), 0);
    assert_eq!(b.fight_menu(side)?.actions, [Continue]);
    assert!(b.check_action(side, switch(2)).is_err());
    Ok(b)
}

fn stop(b: &Battle, side: Side, confused: bool) -> Result<()> {
    let user = b.state().active(side);
    assert!(!user.rampaging());
    assert_eq!(user.rampage_turns(), 0);
    assert_eq!(user.confused(), confused);
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(SPLASH)]);
    b.check_action(side, switch(2))
}

fn duration(side: Side, movement: Move, length: u8) -> Result<()> {
    let mut b = start(side, movement, length)?;
    for turn in 2..=length {
        let t = play(&mut b, side, Continue, SPLASH)?;
        assert_eq!(t.hits[0].movement, movement);
        let user = t.after.active(side);
        assert_eq!(user.rampage_turns(), length - turn);
        assert_eq!(user.pp(movement), 0);
        if turn < length {
            assert!(!user.confused());
            assert_eq!(b.fight_menu(side)?.actions, [Continue]);
        }
    }
    stop(&b, side, true)
}

#[test]
fn player_thrash_lasts_2_turns_on_the_last_pp() -> Result<()> {
    duration(Player, THRASH, 2)
}

#[test]
fn player_thrash_lasts_3_turns_on_the_last_pp() -> Result<()> {
    duration(Player, THRASH, 3)
}

#[test]
fn player_outrage_lasts_2_turns_on_the_last_pp() -> Result<()> {
    duration(Player, OUTRAGE, 2)
}

#[test]
fn player_outrage_lasts_3_turns_on_the_last_pp() -> Result<()> {
    duration(Player, OUTRAGE, 3)
}

#[test]
fn player_petal_dance_lasts_2_turns_on_the_last_pp() -> Result<()> {
    duration(Player, PETAL_DANCE, 2)
}

#[test]
fn player_petal_dance_lasts_3_turns_on_the_last_pp() -> Result<()> {
    duration(Player, PETAL_DANCE, 3)
}

#[test]
fn opponent_thrash_lasts_2_turns_on_the_last_pp() -> Result<()> {
    duration(Opponent, THRASH, 2)
}

#[test]
fn opponent_thrash_lasts_3_turns_on_the_last_pp() -> Result<()> {
    duration(Opponent, THRASH, 3)
}

#[test]
fn opponent_outrage_lasts_2_turns_on_the_last_pp() -> Result<()> {
    duration(Opponent, OUTRAGE, 2)
}

#[test]
fn opponent_outrage_lasts_3_turns_on_the_last_pp() -> Result<()> {
    duration(Opponent, OUTRAGE, 3)
}

#[test]
fn opponent_petal_dance_lasts_2_turns_on_the_last_pp() -> Result<()> {
    duration(Opponent, PETAL_DANCE, 2)
}

#[test]
fn opponent_petal_dance_lasts_3_turns_on_the_last_pp() -> Result<()> {
    duration(Opponent, PETAL_DANCE, 3)
}

fn block(side: Side, movement: Move, duration: u8, confused: bool) -> Result<()> {
    let mut b = start(side, movement, duration)?;
    let t = play(&mut b, side, Continue, PROTECT)?;
    assert!(t.hits.is_empty());
    stop(&b, side, confused)
}

#[test]
fn player_blocking_the_last_thrash_still_causes_confusion() -> Result<()> {
    block(Player, THRASH, 2, true)
}

#[test]
fn player_blocking_the_middle_thrash_prevents_confusion() -> Result<()> {
    block(Player, THRASH, 3, false)
}

#[test]
fn player_blocking_the_last_outrage_still_causes_confusion() -> Result<()> {
    block(Player, OUTRAGE, 2, true)
}

#[test]
fn player_blocking_the_middle_outrage_prevents_confusion() -> Result<()> {
    block(Player, OUTRAGE, 3, false)
}

#[test]
fn player_blocking_the_last_petal_dance_still_causes_confusion() -> Result<()> {
    block(Player, PETAL_DANCE, 2, true)
}

#[test]
fn player_blocking_the_middle_petal_dance_prevents_confusion() -> Result<()> {
    block(Player, PETAL_DANCE, 3, false)
}

#[test]
fn opponent_blocking_the_last_thrash_still_causes_confusion() -> Result<()> {
    block(Opponent, THRASH, 2, true)
}

#[test]
fn opponent_blocking_the_middle_thrash_prevents_confusion() -> Result<()> {
    block(Opponent, THRASH, 3, false)
}

#[test]
fn opponent_blocking_the_last_outrage_still_causes_confusion() -> Result<()> {
    block(Opponent, OUTRAGE, 2, true)
}

#[test]
fn opponent_blocking_the_middle_outrage_prevents_confusion() -> Result<()> {
    block(Opponent, OUTRAGE, 3, false)
}

#[test]
fn opponent_blocking_the_last_petal_dance_still_causes_confusion() -> Result<()> {
    block(Opponent, PETAL_DANCE, 2, true)
}

#[test]
fn opponent_blocking_the_middle_petal_dance_prevents_confusion() -> Result<()> {
    block(Opponent, PETAL_DANCE, 3, false)
}

fn cure(side: Side, ability: Ability, held: Item, confused: bool, after: Item) -> Result<()> {
    let user = mon(SMEARGLE, [OUTRAGE, SPLASH]).ability(ability).item(held);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    b.rolls([0]);
    let first = play(&mut b, side, OUTRAGE, SPLASH)?;
    assert_eq!(first.after.active(side).rampage_turns(), 1);
    assert_eq!(first.after.active(side).item, held);
    let last = play(&mut b, side, Continue, SPLASH)?;
    let user = last.after.active(side);
    assert_eq!(user.confused(), confused);
    assert_eq!(user.item, after);
    Ok(())
}

#[test]
fn player_technician_allows_confusion_after_outrage() -> Result<()> {
    cure(Player, TECHNICIAN, NO_ITEM, true, NO_ITEM)
}

#[test]
fn player_own_tempo_prevents_confusion_after_outrage() -> Result<()> {
    cure(Player, OWN_TEMPO, NO_ITEM, false, NO_ITEM)
}

#[test]
fn player_lum_berry_cures_confusion_after_outrage() -> Result<()> {
    cure(Player, TECHNICIAN, LUM_BERRY, false, NO_ITEM)
}

#[test]
fn player_own_tempo_preserves_the_lum_berry() -> Result<()> {
    cure(Player, OWN_TEMPO, LUM_BERRY, false, LUM_BERRY)
}

#[test]
fn player_persim_berry_cures_confusion_after_outrage() -> Result<()> {
    cure(Player, TECHNICIAN, PERSIM_BERRY, false, NO_ITEM)
}

#[test]
fn player_own_tempo_preserves_the_persim_berry() -> Result<()> {
    cure(Player, OWN_TEMPO, PERSIM_BERRY, false, PERSIM_BERRY)
}

#[test]
fn opponent_technician_allows_confusion_after_outrage() -> Result<()> {
    cure(Opponent, TECHNICIAN, NO_ITEM, true, NO_ITEM)
}

#[test]
fn opponent_own_tempo_prevents_confusion_after_outrage() -> Result<()> {
    cure(Opponent, OWN_TEMPO, NO_ITEM, false, NO_ITEM)
}

#[test]
fn opponent_lum_berry_cures_confusion_after_outrage() -> Result<()> {
    cure(Opponent, TECHNICIAN, LUM_BERRY, false, NO_ITEM)
}

#[test]
fn opponent_own_tempo_preserves_the_lum_berry() -> Result<()> {
    cure(Opponent, OWN_TEMPO, LUM_BERRY, false, LUM_BERRY)
}

#[test]
fn opponent_persim_berry_cures_confusion_after_outrage() -> Result<()> {
    cure(Opponent, TECHNICIAN, PERSIM_BERRY, false, NO_ITEM)
}

#[test]
fn opponent_own_tempo_preserves_the_persim_berry() -> Result<()> {
    cure(Opponent, OWN_TEMPO, PERSIM_BERRY, false, PERSIM_BERRY)
}
