//! Each low-level Magikarp gives 21 XP. Farfetch'd normally stays at level 30.
use super::*;

fn duck() -> Mon {
    mon(FARFETCH_D, [QUICK_ATTACK, SPLASH])
        .form(form::GALARIAN)
        .level(30)
}

pub(super) fn hit(b: &mut Battle, critical: bool) -> Result<()> {
    let turn = b
        .roll_in(24, if critical { 0 } else { 23 })
        .turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(turn.hits.len(), 1);
    assert_eq!(turn.hits[0].critical, critical);
    Ok(())
}

fn streak(lead: Mon, timing: Evolution, hits: &[bool], more: bool) -> Result<Battle> {
    let foes = vec![target(); hits.len() + usize::from(more)];
    let mut b = Battle::builder(lead, foes).evolution(timing).start()?;
    for &critical in hits {
        hit(&mut b, critical)?;
    }
    Ok(b)
}

fn victory(lead: Mon, timing: Evolution, hits: &[bool]) -> Result<Battle> {
    let mut b = streak(lead, timing, hits, false)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    b.finish()?;
    Ok(b)
}

#[test]
fn three_critical_hits_allow_evolution_without_a_level() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true; 3])?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.level, 30);
    assert_eq!(member.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn two_critical_hits_and_an_ordinary_hit_do_not_suffice() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true, true, false])?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn the_fourth_critical_hit_keeps_the_evolution_available() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true; 4])?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn an_ordinary_hit_does_not_reset_the_count() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true, false, true, true])?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn the_kanto_form_stays_farfetchd() -> Result<()> {
    let b = victory(duck().form(form::PLAIN), AfterBattle, &[true; 3])?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn the_new_species_has_the_plain_form() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true; 3])?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.species, SIRFETCH_D);
    assert_eq!(member.form, form::PLAIN);
    Ok(())
}

#[test]
fn the_result_names_sirfetchd_after_the_third_hit() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true; 3])?;
    b.messages()
        .assert_order(&["What? Farfetch'd is evolving!", "evolved into Sirfetch'd!"]);
    Ok(())
}

#[test]
fn two_hits_give_no_evolution_message() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true, true, false])?;
    b.messages().assert_absent("evolving!");
    Ok(())
}

#[test]
fn sirfetchd_learns_counter() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true; 3])?;
    assert!(b.party(Player, 1)?.moves.contains(&COUNTER));
    Ok(())
}

#[test]
fn farfetchd_does_not_learn_counter() -> Result<()> {
    let b = victory(duck(), AfterBattle, &[true, true, false])?;
    assert!(!b.party(Player, 1)?.moves.contains(&COUNTER));
    Ok(())
}

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_prevents_evolution_after_three_critical_hits() -> Result<()> {
    let b = victory(duck().item(item::EVERSTONE), AfterBattle, &[true; 3])?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn a_leek_does_not_prevent_evolution() -> Result<()> {
    let b = victory(duck().item(item::LEEK), AfterBattle, &[true; 3])?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn evolution_does_not_consume_a_leek() -> Result<()> {
    let b = victory(duck().item(item::LEEK), AfterBattle, &[true; 3])?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.species, SIRFETCH_D);
    assert_eq!(member.item, item::LEEK);
    Ok(())
}

#[test]
fn the_holder_keeps_everstone() -> Result<()> {
    let b = victory(duck().item(item::EVERSTONE), AfterBattle, &[true; 3])?;
    assert_eq!(b.party(Player, 1)?.item, item::EVERSTONE);
    Ok(())
}

// The third opponent gives the first level. A fourth opponent stays in reserve.
fn third_level(timing: Evolution, held: Item, third: bool) -> Result<Battle> {
    let lead = duck().xp_to_next(43).item(held);
    let b = streak(lead, timing, &[true, true, third], true)?;
    assert_eq!(b.player().level, 31);
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(b)
}

#[test]
fn a_level_on_the_third_critical_hit_permits_evolution_during_battle() -> Result<()> {
    let b = third_level(DuringBattle, item::NO_ITEM, true)?;
    assert_eq!(b.player().species, SIRFETCH_D);
    Ok(())
}

#[test]
fn a_level_on_an_ordinary_third_hit_leaves_farfetchd_in_battle() -> Result<()> {
    let b = third_level(DuringBattle, item::NO_ITEM, false)?;
    assert_eq!(b.player().species, FARFETCH_D);
    Ok(())
}

#[test]
fn the_after_battle_setting_keeps_farfetchd_for_the_fourth_opponent() -> Result<()> {
    let b = third_level(AfterBattle, item::NO_ITEM, true)?;
    assert_eq!(b.player().species, FARFETCH_D);
    Ok(())
}

#[test]
#[ignore = "Everstone does not prevent this evolution. See docs/regressions.md."]
fn everstone_prevents_evolution_during_battle_after_three_critical_hits() -> Result<()> {
    let b = third_level(DuringBattle, item::EVERSTONE, true)?;
    assert_eq!(b.player().species, FARFETCH_D);
    Ok(())
}

#[test]
fn the_during_battle_setting_also_allows_evolution_without_a_level_on_exit() -> Result<()> {
    let b = victory(duck(), DuringBattle, &[true; 3])?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn a_critical_hit_on_the_final_knockout_waits_for_exit() -> Result<()> {
    let b = streak(duck().xp_to_next(43), DuringBattle, &[true; 3], false)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    assert_eq!(b.player().species, FARFETCH_D);
    Ok(())
}

#[test]
fn a_forfeit_does_not_allow_evolution() -> Result<()> {
    let mut b = streak(duck(), AfterBattle, &[true; 3], true)?;
    b.turn(Forfeit, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn a_tower_battle_does_not_allow_evolution() -> Result<()> {
    let mut b = Battle::builder(duck(), vec![target(); 3])
        .evolution(AfterBattle)
        .format(BattleFormat::Tower)
        .start()?;
    for _ in 0..3 {
        hit(&mut b, true)?;
    }
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

fn injured(hp: u16, critical: bool) -> Result<Battle> {
    let target = mon(MAGIKARP, [SPLASH, DRAGON_RAGE]).level(5).hp(1);
    let mut b = Battle::builder(
        [duck().hp(hp), mon(RAICHU, [QUICK_ATTACK])],
        vec![target; 4],
    )
    .evolution(AfterBattle)
    .start()?;
    for crit in [true, true, critical] {
        hit(&mut b, crit)?;
    }
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.party(Player, 1)?.hp, hp - 40);
    if hp == 40 {
        assert_eq!(b.player().slot, 2);
    }
    hit(&mut b, false)?;
    assert_eq!(b.party(Player, 1)?.hp, hp - 40);
    b.finish()?;
    Ok(b)
}

#[test]
#[ignore = "The fainted member evolves and gains HP. See docs/regressions.md."]
fn a_fainted_farfetchd_cannot_evolve_at_zero_hp() -> Result<()> {
    let b = injured(40, true)?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn a_survivor_can_evolve_at_one_hp() -> Result<()> {
    let b = injured(41, true)?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
#[ignore = "The fainted member evolves and gains HP. See docs/regressions.md."]
fn a_fainted_member_stays_at_zero_hp_after_three_critical_hits() -> Result<()> {
    let b = injured(40, true)?;
    assert_eq!(b.party(Player, 1)?.hp, 0);
    Ok(())
}

#[test]
fn a_fainted_member_stays_at_zero_hp_after_two_critical_hits() -> Result<()> {
    let b = injured(40, false)?;
    assert_eq!(b.party(Player, 1)?.hp, 0);
    Ok(())
}

#[test]
fn a_survivor_gains_the_increase_in_maximum_hp() -> Result<()> {
    let b = injured(41, true)?;
    assert_eq!(b.party(Player, 1)?.hp, 7);
    Ok(())
}

#[test]
fn a_survivor_without_evolution_keeps_one_hp() -> Result<()> {
    let b = injured(41, false)?;
    assert_eq!(b.party(Player, 1)?.hp, 1);
    Ok(())
}

fn share(first: u8, second: u8) -> Result<Battle> {
    let foes = vec![target(); usize::from(first + second)];
    let mut b = Battle::builder([duck(), duck()], foes)
        .evolution(AfterBattle)
        .start()?;
    for _ in 0..first {
        hit(&mut b, true)?;
    }
    b.turn(switch(2), SPLASH)?;
    for _ in 0..second {
        hit(&mut b, true)?;
    }
    b.finish()?;
    Ok(b)
}

#[test]
fn the_first_member_can_evolve_after_a_switch() -> Result<()> {
    let b = share(3, 1)?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn the_first_member_cannot_count_the_replacements_hit() -> Result<()> {
    let b = share(2, 1)?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn the_replacement_can_earn_its_own_evolution() -> Result<()> {
    let b = share(1, 3)?;
    assert_eq!(b.party(Player, 2)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn the_replacement_cannot_count_the_leads_hit() -> Result<()> {
    let b = share(1, 2)?;
    assert_eq!(b.party(Player, 2)?.species, FARFETCH_D);
    Ok(())
}

fn return_to_battle(third: bool) -> Result<Battle> {
    let mut b = Battle::builder([duck(), mon(EEVEE, [SPLASH])], vec![target(); 3])
        .evolution(AfterBattle)
        .start()?;
    hit(&mut b, true)?;
    hit(&mut b, true)?;
    b.turn(switch(2), SPLASH)?;
    b.turn(switch(1), SPLASH)?;
    hit(&mut b, third)?;
    b.finish()?;
    Ok(b)
}

#[test]
fn the_count_survives_a_switch_out_and_back() -> Result<()> {
    let b = return_to_battle(true)?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn the_switch_itself_does_not_count_as_a_hit() -> Result<()> {
    let b = return_to_battle(false)?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

// Each kick has its own critical check. Dragon Rage ends the battle.
fn kicks(third: bool) -> Result<Battle> {
    let user = mon(FARFETCH_D, [DOUBLE_KICK, DRAGON_RAGE])
        .form(form::GALARIAN)
        .level(30);
    let other = mon(SHUCKLE, [SPLASH]).level(100).hp(40);
    let mut b = Battle::builder(user, other)
        .evolution(AfterBattle)
        .start()?;
    for pair in [[true, true], [third, false]] {
        for crit in pair {
            b.roll_in(24, if crit { 0 } else { 1 });
        }
        let t = b.turn(DOUBLE_KICK, SPLASH)?;
        assert_eq!(t.hits.iter().map(|h| h.critical).collect::<Vec<_>>(), pair);
    }
    assert!(!b.opponent().fainted());
    b.turn(DRAGON_RAGE, SPLASH)?;
    b.finish()?;
    Ok(b)
}

#[test]
fn three_critical_kicks_in_two_turns_permit_evolution() -> Result<()> {
    let b = kicks(true)?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn two_critical_kicks_in_two_turns_do_not_permit_evolution() -> Result<()> {
    let b = kicks(false)?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn the_b_button_can_stop_the_evolution_after_three_critical_hits() -> Result<()> {
    let mut b = streak(duck(), AfterBattle, &[true; 3], false)?;
    b.cancel_evolution(1).finish()?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    b.messages().assert_has("Huh? Farfetch'd stopped evolving!");
    Ok(())
}

// A faint does not remove earlier critical hits. The member needs HP at victory.
fn revive_before_victory(return_to_field: bool, third: bool) -> Result<Battle> {
    let foe = mon(MAGIKARP, [SPLASH, DRAGON_RAGE]).level(5).hp(1);
    let count = if return_to_field { 3 } else { 4 };
    let mut b = Battle::builder(
        [duck().hp(40), mon(RAICHU, [QUICK_ATTACK, SPLASH])],
        vec![foe; count],
    )
    .bag([(item::REVIVE, 1)])
    .evolution(AfterBattle)
    .start()?;
    hit(&mut b, true)?;
    hit(&mut b, true)?;
    if !return_to_field {
        hit(&mut b, third)?;
    }
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert!(b.party(Player, 1)?.fainted());
    b.turn(use_item(item::REVIVE).on(1), SPLASH)?;
    assert!(!b.party(Player, 1)?.fainted());
    if return_to_field {
        b.turn(switch(1), SPLASH)?;
    }
    hit(&mut b, return_to_field && third)?;
    b.finish()?;
    Ok(b)
}

#[test]
fn a_revived_farfetchd_can_evolve_from_the_bench() -> Result<()> {
    let b = revive_before_victory(false, true)?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn two_critical_hits_before_a_revive_do_not_permit_evolution() -> Result<()> {
    let b = revive_before_victory(false, false)?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn a_critical_hit_after_a_revive_can_complete_the_three_hits() -> Result<()> {
    let b = revive_before_victory(true, true)?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
fn an_ordinary_hit_after_a_revive_keeps_farfetchd() -> Result<()> {
    let b = revive_before_victory(true, false)?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}
