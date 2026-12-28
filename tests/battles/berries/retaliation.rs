use super::*;
use ability::{CUTE_CHARM, MAGIC_GUARD, PARENTAL_BOND, UNNERVE};
use item::{JABOCA_BERRY, PROTECT_PADS, ROWAP_BERRY};

fn retaliation(b: &Battle, t: &Turn, side: Side, berry: Item, activates: bool) -> Result<()> {
    let user = t.before.active(side);
    let cost = if activates { user.max_hp / 8 } else { 0 };
    assert_eq!(t.after.active(side).hp, user.hp.saturating_sub(cost));
    held(b, side.other(), if activates { NO_ITEM } else { berry })
}

fn attack(side: Side, berry: Item, movement: Move, activates: bool) -> Result<()> {
    let user = mon(MEW, [movement]);
    let holder = mon(SNORLAX, [SPLASH]).item(berry);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert!(t.hits[0].damage() > 0);
    assert!(t.hits[0].hp_after > 0);
    retaliation(&b, &t, side, berry, activates)
}

fn immunity(
    side: Side,
    berry: Item,
    movement: Move,
    source: Ability,
    activates: bool,
) -> Result<()> {
    let user = mon(CLEFAIRY, [movement]).ability(source);
    let holder = mon(EEVEE, [SPLASH]).item(berry);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    retaliation(&b, &t, side, berry, activates)
}

fn knockout(side: Side, berry: Item, movement: Move, answer: Move) -> Result<()> {
    let user = mon(MEW, [movement]);
    let holder = mon(EEVEE, [answer]).item(berry).hp(1);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, movement, answer)?;
    assert_eq!(t.after.active(side.other()).hp, u16::from(answer != SPLASH));
    if answer == ENDURE {
        assert_eq!(t.hits[0].survival, Some(Survival::Endure));
    }
    retaliation(&b, &t, side, berry, answer != PROTECT)
}

fn unnerve(side: Side, berry: Item, movement: Move) -> Result<()> {
    let user = mon(AERODACTYL, [movement]).ability(UNNERVE);
    let holder = mon(MEW, [SPLASH]).item(berry);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    retaliation(&b, &t, side, berry, true)
}

fn pads(side: Side, accessory: Item) -> Result<()> {
    let user = mon(MEW, [TACKLE]).item(accessory);
    let holder = mon(EEVEE, [SPLASH]).item(JABOCA_BERRY);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    held(&b, side, accessory)?;
    retaliation(&b, &t, side, JABOCA_BERRY, true)
}

// Kangaskhan has 180 HP. A single activation removes 22 HP.
fn twice(side: Side, berry: Item, movement: Move, hp: u16, hits: usize) -> Result<()> {
    let user = mon(KANGASKHAN, [movement]).ability(PARENTAL_BOND).hp(hp);
    let holder = mon(MEW, [SPLASH]).item(berry);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.before.active(side).max_hp, 180);
    assert_eq!(t.hits.len(), hits);
    assert!(t.hits.iter().all(|h| h.damage() > 0));
    retaliation(&b, &t, side, berry, true)
}

fn avoid(side: Side, berry: Item, movement: Move, roll: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]),
        mon(SNORLAX, [SPLASH]).item(berry),
    )?;
    b.accuracy_roll(side, roll);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), usize::from(roll < 90));
    retaliation(&b, &t, side, berry, roll < 90)
}

both_sides!(pads_do_not_block_jaboca, pads(PROTECT_PADS));
both_sides!(contact_alone_allows_jaboca, pads(NO_ITEM));
both_sides!(
    jaboca_accepts_its_category,
    attack(JABOCA_BERRY, TACKLE, true)
);
both_sides!(
    jaboca_rejects_the_other_category,
    attack(JABOCA_BERRY, WATER_GUN, false)
);
both_sides!(
    jaboca_accepts_fixed_damage,
    attack(JABOCA_BERRY, SEISMIC_TOSS, true)
);
both_sides!(
    jaboca_accepts_a_noncontact_hit,
    attack(JABOCA_BERRY, EARTHQUAKE, true)
);
both_sides!(
    jaboca_uses_the_category_of_psystrike,
    attack(JABOCA_BERRY, PSYSTRIKE, false)
);
both_sides!(
    jaboca_reacts_on_a_knockout,
    knockout(JABOCA_BERRY, TACKLE, SPLASH)
);
both_sides!(
    jaboca_reacts_after_endure,
    knockout(JABOCA_BERRY, TACKLE, ENDURE)
);
both_sides!(
    jaboca_does_not_react_to_protect,
    knockout(JABOCA_BERRY, TACKLE, PROTECT)
);
both_sides!(jaboca_ignores_unnerve, unnerve(JABOCA_BERRY, TACKLE));
both_sides!(
    jaboca_stays_with_magic_guard,
    immunity(JABOCA_BERRY, TACKLE, MAGIC_GUARD, false)
);
both_sides!(
    jaboca_activates_with_cute_charm,
    immunity(JABOCA_BERRY, TACKLE, CUTE_CHARM, true)
);
both_sides!(
    jaboca_stops_the_second_hit_when_the_attacker_faints,
    twice(JABOCA_BERRY, SEISMIC_TOSS, 22, 1)
);
both_sides!(
    jaboca_allows_the_second_hit_at_one_hp,
    twice(JABOCA_BERRY, SEISMIC_TOSS, 23, 2)
);
both_sides!(
    jaboca_activates_only_once_per_pair,
    twice(JABOCA_BERRY, SEISMIC_TOSS, 180, 2)
);
both_sides!(
    jaboca_reacts_to_the_last_hit_roll,
    avoid(JABOCA_BERRY, AQUA_TAIL, 89)
);
both_sides!(
    jaboca_ignores_the_first_miss_roll,
    avoid(JABOCA_BERRY, AQUA_TAIL, 90)
);
both_sides!(
    rowap_accepts_its_category,
    attack(ROWAP_BERRY, WATER_GUN, true)
);
both_sides!(
    rowap_rejects_the_other_category,
    attack(ROWAP_BERRY, TACKLE, false)
);
both_sides!(
    rowap_accepts_fixed_damage,
    attack(ROWAP_BERRY, DRAGON_RAGE, true)
);
both_sides!(
    rowap_accepts_a_noncontact_hit,
    attack(ROWAP_BERRY, SURF, true)
);
both_sides!(
    rowap_uses_the_category_of_psystrike,
    attack(ROWAP_BERRY, PSYSTRIKE, true)
);
both_sides!(
    rowap_reacts_on_a_knockout,
    knockout(ROWAP_BERRY, WATER_GUN, SPLASH)
);
both_sides!(
    rowap_reacts_after_endure,
    knockout(ROWAP_BERRY, WATER_GUN, ENDURE)
);
both_sides!(
    rowap_does_not_react_to_protect,
    knockout(ROWAP_BERRY, WATER_GUN, PROTECT)
);
both_sides!(rowap_ignores_unnerve, unnerve(ROWAP_BERRY, WATER_GUN));
both_sides!(
    rowap_stays_with_magic_guard,
    immunity(ROWAP_BERRY, WATER_GUN, MAGIC_GUARD, false)
);
both_sides!(
    rowap_activates_with_cute_charm,
    immunity(ROWAP_BERRY, WATER_GUN, CUTE_CHARM, true)
);
both_sides!(
    rowap_stops_the_second_hit_when_the_attacker_faints,
    twice(ROWAP_BERRY, DRAGON_RAGE, 22, 1)
);
both_sides!(
    rowap_allows_the_second_hit_at_one_hp,
    twice(ROWAP_BERRY, DRAGON_RAGE, 23, 2)
);
both_sides!(
    rowap_activates_only_once_per_pair,
    twice(ROWAP_BERRY, DRAGON_RAGE, 180, 2)
);
both_sides!(
    rowap_reacts_to_the_last_hit_roll,
    avoid(ROWAP_BERRY, SONIC_BOOM, 89)
);
both_sides!(
    rowap_ignores_the_first_miss_roll,
    avoid(ROWAP_BERRY, SONIC_BOOM, 90)
);
