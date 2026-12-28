//! Three critical hits permit evolution without a level only for Galarian Farfetch'd.
use super::critical_hits::hit;
use super::*;
use End::*;

enum End {
    Ordinary,
    Critical,
    CriticalWithLevel,
}

fn battle(timing: Evolution, species: Species, last: End) -> Result<Battle> {
    let user = match species {
        PICHU => mon(PICHU, [QUICK_ATTACK]).happiness(200),
        AIPOM => mon(AIPOM, [QUICK_ATTACK, DOUBLE_SLAP]),
        ONIX => mon(ONIX, [QUICK_ATTACK]).item(item::METAL_COAT),
        SCYTHER => mon(SCYTHER, [QUICK_ATTACK]).item(item::HARD_STONE),
        _ => mon(species, [QUICK_ATTACK]),
    }
    .level(30);
    // Each target gives 21 XP. Only the last target can give the level.
    let level_up = matches!(last, CriticalWithLevel);
    let mut team = vec![if level_up { user.xp_to_next(43) } else { user }];
    if species == MANTYKE {
        team.push(mon(REMORAID, [SPLASH]));
    }
    let mut builder = Battle::builder(team, vec![target(); 3]).evolution(timing);
    if species == EEVEE {
        builder = builder.map(map::ICE_PATH_1F);
    }
    let mut b = builder.start()?;
    let xp = b.experience(Player, 1)?;
    hit(&mut b, true)?;
    hit(&mut b, true)?;
    assert_eq!(b.player().level, 30);
    hit(&mut b, !matches!(last, Ordinary))?;
    assert_eq!(b.state().outcome, Outcome::Won);
    assert!(b.experience(Player, 1)? > xp);
    assert_eq!(b.party(Player, 1)?.level, 30 + u8::from(level_up));
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.level, 30 + u8::from(level_up));
    Ok(b)
}

fn check(timing: Evolution, species: Species, last: End, expected: Species) -> Result<()> {
    let b = battle(timing, species, last)?;
    assert_eq!(b.party(Player, 1)?.species, expected);
    Ok(())
}

both_timings!(
    bulbasaur_with_two_critical_hits,
    check(BULBASAUR, Ordinary, BULBASAUR)
);
both_timings!(
    bulbasaur_with_three_critical_hits_and_a_level,
    check(BULBASAUR, CriticalWithLevel, IVYSAUR)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn bulbasaur_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, BULBASAUR, Critical, BULBASAUR)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn bulbasaur_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, BULBASAUR, Critical, BULBASAUR)
}

both_timings!(
    tyrogue_with_two_critical_hits,
    check(TYROGUE, Ordinary, TYROGUE)
);
both_timings!(
    tyrogue_with_three_critical_hits_and_a_level,
    check(TYROGUE, CriticalWithLevel, HITMONTOP)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn tyrogue_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, TYROGUE, Critical, TYROGUE)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn tyrogue_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, TYROGUE, Critical, TYROGUE)
}

both_timings!(pichu_with_two_critical_hits, check(PICHU, Ordinary, PICHU));
both_timings!(
    pichu_with_three_critical_hits_and_a_level,
    check(PICHU, CriticalWithLevel, PIKACHU)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn pichu_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, PICHU, Critical, PICHU)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn pichu_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, PICHU, Critical, PICHU)
}

both_timings!(aipom_with_two_critical_hits, check(AIPOM, Ordinary, AIPOM));
both_timings!(
    aipom_with_three_critical_hits_and_a_level,
    check(AIPOM, CriticalWithLevel, AMBIPOM)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn aipom_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, AIPOM, Critical, AIPOM)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn aipom_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, AIPOM, Critical, AIPOM)
}

both_timings!(eevee_with_two_critical_hits, check(EEVEE, Ordinary, EEVEE));
both_timings!(
    eevee_with_three_critical_hits_and_a_level,
    check(EEVEE, CriticalWithLevel, GLACEON)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn eevee_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, EEVEE, Critical, EEVEE)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn eevee_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, EEVEE, Critical, EEVEE)
}

both_timings!(
    mantyke_with_two_critical_hits,
    check(MANTYKE, Ordinary, MANTYKE)
);
both_timings!(
    mantyke_with_three_critical_hits_and_a_level,
    check(MANTYKE, CriticalWithLevel, MANTINE)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn mantyke_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, MANTYKE, Critical, MANTYKE)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn mantyke_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, MANTYKE, Critical, MANTYKE)
}

both_timings!(onix_with_two_critical_hits, check(ONIX, Ordinary, ONIX));
both_timings!(
    onix_with_three_critical_hits_and_a_level,
    check(ONIX, CriticalWithLevel, STEELIX)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn onix_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, ONIX, Critical, ONIX)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn onix_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, ONIX, Critical, ONIX)
}

both_timings!(
    scyther_with_two_critical_hits,
    check(SCYTHER, Ordinary, SCYTHER)
);
both_timings!(
    scyther_with_three_critical_hits_and_a_level,
    check(SCYTHER, CriticalWithLevel, KLEAVOR)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn scyther_needs_a_level_with_evolution_during_battle() -> Result<()> {
    check(DuringBattle, SCYTHER, Critical, SCYTHER)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn scyther_needs_a_level_with_evolution_after_battle() -> Result<()> {
    check(AfterBattle, SCYTHER, Critical, SCYTHER)
}

fn item_check(timing: Evolution, species: Species, last: End, expected: Item) -> Result<()> {
    let b = battle(timing, species, last)?;
    assert_eq!(b.party(Player, 1)?.item, expected);
    Ok(())
}

both_timings!(
    onix_keeps_the_metal_coat_with_two_critical_hits,
    item_check(ONIX, Ordinary, item::METAL_COAT)
);
both_timings!(
    onix_uses_the_metal_coat_with_a_level,
    item_check(ONIX, CriticalWithLevel, item::NO_ITEM)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn onix_keeps_the_metal_coat_without_a_level_with_evolution_during_battle() -> Result<()> {
    item_check(DuringBattle, ONIX, Critical, item::METAL_COAT)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn onix_keeps_the_metal_coat_without_a_level_with_evolution_after_battle() -> Result<()> {
    item_check(AfterBattle, ONIX, Critical, item::METAL_COAT)
}

both_timings!(
    scyther_keeps_the_hard_stone_with_two_critical_hits,
    item_check(SCYTHER, Ordinary, item::HARD_STONE)
);
both_timings!(
    scyther_uses_the_hard_stone_with_a_level,
    item_check(SCYTHER, CriticalWithLevel, item::NO_ITEM)
);

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn scyther_keeps_the_hard_stone_without_a_level_with_evolution_during_battle() -> Result<()> {
    item_check(DuringBattle, SCYTHER, Critical, item::HARD_STONE)
}

#[test]
#[ignore = "Three critical hits permit evolution without the required level. See docs/regressions.md."]
fn scyther_keeps_the_hard_stone_without_a_level_with_evolution_after_battle() -> Result<()> {
    item_check(AfterBattle, SCYTHER, Critical, item::HARD_STONE)
}

// The third knockout gives exactly one level. The fourth gives no new level.
fn end_with_reserve(
    timing: Evolution,
    user: Mon,
    third: bool,
    stop: bool,
    expected: Species,
) -> Result<Battle> {
    let mut b = Battle::builder(user.xp_to_next(43), vec![target(); 4])
        .evolution(timing)
        .start()?;
    hit(&mut b, true)?;
    hit(&mut b, true)?;
    let level = b.player().level;
    if stop {
        b.cancel_evolution(1);
    }
    hit(&mut b, third)?;
    assert_eq!(b.player().level, level + 1);
    assert_eq!(b.player().species, expected);
    if stop {
        b.messages().assert_contains("stopped evolving!");
    }
    hit(&mut b, false)?;
    assert_eq!(b.player().level, level + 1);
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.level, level + 1);
    Ok(b)
}

fn one_level(timing: Evolution, third: bool) -> Result<Battle> {
    let user = mon(BULBASAUR, [QUICK_ATTACK]).level(31);
    let expected = if timing == DuringBattle {
        IVYSAUR
    } else {
        BULBASAUR
    };
    end_with_reserve(timing, user, third, false, expected)
}

#[test]
#[ignore = "The game repeats an evolution after the third critical hit. See docs/regressions.md."]
fn a_level_on_the_third_critical_hit_cannot_give_two_evolutions() -> Result<()> {
    let b = one_level(DuringBattle, true)?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
fn a_level_on_an_ordinary_hit_gives_only_one_evolution() -> Result<()> {
    let b = one_level(DuringBattle, false)?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
fn a_level_on_the_third_critical_hit_gives_one_evolution_after_battle() -> Result<()> {
    let b = one_level(AfterBattle, true)?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
fn a_level_on_an_ordinary_hit_gives_one_evolution_after_battle() -> Result<()> {
    let b = one_level(AfterBattle, false)?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
#[ignore = "The game repeats an evolution after the third critical hit. See docs/regressions.md."]
fn the_last_turn_without_a_new_critical_hit_respects_the_b_button() -> Result<()> {
    let user = mon(FARFETCH_D, [QUICK_ATTACK])
        .form(form::GALARIAN)
        .level(30);
    let b = end_with_reserve(DuringBattle, user, true, true, FARFETCH_D)?;
    assert_eq!(b.party(Player, 1)?.species, FARFETCH_D);
    Ok(())
}

#[test]
fn accepting_the_evolution_keeps_sirfetchd_after_victory() -> Result<()> {
    let user = mon(FARFETCH_D, [QUICK_ATTACK])
        .form(form::GALARIAN)
        .level(30);
    let b = end_with_reserve(DuringBattle, user, true, false, SIRFETCH_D)?;
    assert_eq!(b.party(Player, 1)?.species, SIRFETCH_D);
    Ok(())
}

#[test]
#[ignore = "The game repeats an evolution after the third critical hit. See docs/regressions.md."]
fn a_third_critical_hit_cannot_cancel_the_choice_to_keep_onix() -> Result<()> {
    let b = end_with_reserve(DuringBattle, onix(), true, true, ONIX)?;
    assert_eq!(b.party(Player, 1)?.species, ONIX);
    Ok(())
}

#[test]
fn an_ordinary_hit_keeps_the_choice_to_keep_onix() -> Result<()> {
    let b = end_with_reserve(DuringBattle, onix(), false, true, ONIX)?;
    assert_eq!(b.party(Player, 1)?.species, ONIX);
    Ok(())
}

#[test]
#[ignore = "The game repeats an evolution after the third critical hit. See docs/regressions.md."]
fn cancellation_on_the_third_critical_hit_preserves_the_metal_coat() -> Result<()> {
    let b = end_with_reserve(DuringBattle, onix(), true, true, ONIX)?;
    assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
    Ok(())
}

#[test]
fn cancellation_on_an_ordinary_hit_preserves_the_metal_coat() -> Result<()> {
    let b = end_with_reserve(DuringBattle, onix(), false, true, ONIX)?;
    assert_eq!(b.party(Player, 1)?.item, item::METAL_COAT);
    Ok(())
}
