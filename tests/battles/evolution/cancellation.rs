//! Supply a choice to the game only for the specified party slot.
use super::*;

fn single(timing: Evolution, stop: bool) -> Result<Battle> {
    let mut b = trainer(onix(), timing).start()?;
    if timing == DuringBattle && stop {
        b.cancel_evolution(1);
    }
    knockout(&mut b)?;
    if timing == AfterBattle {
        knockout(&mut b)?;
        if stop {
            b.cancel_evolution(1);
        }
        b.finish()?;
    }
    Ok(b)
}

macro_rules! check_choice {
    ($module:ident, $timing:expr) => {
        mod $module {
            use super::*;

            #[test]
            fn b_keeps_onix_in_the_party() -> Result<()> {
                let b = single($timing, true)?;
                assert_eq!(b.party(Player, 1)?.species, ONIX);
                Ok(())
            }

            #[test]
            fn without_b_onix_evolves_into_steelix() -> Result<()> {
                let b = single($timing, false)?;
                assert_eq!(b.party(Player, 1)?.species, STEELIX);
                Ok(())
            }

            #[test]
            fn cancellation_preserves_the_metal_coat() -> Result<()> {
                let b = single($timing, true)?;
                assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
                Ok(())
            }

            #[test]
            fn a_completed_evolution_consumes_the_metal_coat() -> Result<()> {
                let b = single($timing, false)?;
                let member = b.party(Player, 1)?;
                assert_eq!(member.species, STEELIX);
                assert_eq!(member.item, item::NO_ITEM);
                Ok(())
            }

            #[test]
            fn cancellation_keeps_the_level_gain() -> Result<()> {
                let b = single($timing, true)?;
                assert_eq!(b.party(Player, 1)?.level, 31);
                Ok(())
            }

            #[test]
            fn cancellation_prevents_iron_tail() -> Result<()> {
                let b = single($timing, true)?;
                assert!(!b.party(Player, 1)?.moves.contains(&IRON_TAIL));
                Ok(())
            }

            #[test]
            fn steelix_learns_iron_tail() -> Result<()> {
                let b = single($timing, false)?;
                assert!(b.party(Player, 1)?.moves.contains(&IRON_TAIL));
                Ok(())
            }

            #[test]
            fn the_game_announces_the_cancellation() -> Result<()> {
                let b = single($timing, true)?;
                b.messages()
                    .assert_order(&["What? Onix is evolving!", "Huh? Onix stopped evolving!"]);
                b.messages().assert_absent("evolved into Steelix!");
                Ok(())
            }

            #[test]
            fn the_game_announces_the_completed_evolution() -> Result<()> {
                let b = single($timing, false)?;
                b.messages()
                    .assert_order(&["What? Onix is evolving!", "evolved into Steelix!"]);
                b.messages().assert_absent("stopped evolving!");
                Ok(())
            }

            #[test]
            fn an_earlier_cancellation_does_not_stop_the_next_evolution() -> Result<()> {
                let b = pair($timing, &[1])?;
                assert_eq!(b.party(Player, 2)?.species, IVYSAUR);
                Ok(())
            }

            #[test]
            fn a_later_cancellation_does_not_stop_the_first_evolution() -> Result<()> {
                let b = pair($timing, &[2])?;
                assert_eq!(b.party(Player, 1)?.species, STEELIX);
                Ok(())
            }

            #[test]
            fn the_reserve_can_keep_its_item() -> Result<()> {
                let b = pair($timing, &[1])?;
                assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
                Ok(())
            }

            #[test]
            fn the_active_member_can_cancel_without_restoring_the_reserves_item() -> Result<()> {
                let b = pair($timing, &[2])?;
                assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
                Ok(())
            }

            #[test]
            fn two_cancellations_keep_both_members() -> Result<()> {
                let b = pair($timing, &[1, 2])?;
                assert_eq!(species(&b)?, [ONIX, BULBASAUR]);
                Ok(())
            }

            #[test]
            fn both_members_can_evolve() -> Result<()> {
                let b = pair($timing, &[])?;
                assert_eq!(species(&b)?, [STEELIX, IVYSAUR]);
                Ok(())
            }
        }
    };
}

fn species(b: &Battle) -> Result<[Species; 2]> {
    Ok([b.party(Player, 1)?.species, b.party(Player, 2)?.species])
}

// The two members share the first knockout. Each needs one XP.
fn pair(timing: Evolution, stops: &[u8]) -> Result<Battle> {
    let mut b = trainer([onix(), bulbasaur()], timing)
        .frame_budget(3600)
        .start()?;
    b.turn(switch(2), SPLASH)?;
    if timing == AfterBattle {
        knockout(&mut b)?;
        knockout(&mut b)?;
    }
    for &slot in stops {
        b.cancel_evolution(slot);
    }
    if timing == DuringBattle {
        knockout(&mut b)?;
    } else {
        b.finish()?;
    }
    Ok(b)
}

check_choice!(during_battle, DuringBattle);
check_choice!(after_battle, AfterBattle);

#[test]
fn cancellation_keeps_the_active_member() -> Result<()> {
    let b = single(DuringBattle, true)?;
    assert_eq!(b.player().species, ONIX);
    Ok(())
}

#[test]
fn cancellation_keeps_the_active_item() -> Result<()> {
    let b = single(DuringBattle, true)?;
    assert_eq!(b.player().item, item::METAL_COAT);
    Ok(())
}

#[test]
fn the_next_knockout_without_a_level_does_not_repeat_the_offer() -> Result<()> {
    let mut b = single(DuringBattle, true)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, ONIX);
    b.messages().assert_absent("evolving");
    Ok(())
}

#[test]
fn the_item_stays_with_onix_at_battle_exit() -> Result<()> {
    let mut b = single(DuringBattle, true)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
    Ok(())
}
