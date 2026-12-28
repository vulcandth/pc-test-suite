use super::*;
use Status::{Burn, Healthy, Paralysis, Poison, Toxic};
use ability::{ARMOR_TAIL, CUD_CHEW};
use item::{
    APICOT_BERRY, CHERI_BERRY, FIGY_BERRY, GANLON_BERRY, KEE_BERRY, LIECHI_BERRY, LUM_BERRY,
    MARANGABERRY, METAL_COAT, ORAN_BERRY, PECHA_BERRY, PETAYA_BERRY, RAWST_BERRY, SALAC_BERRY,
    SITRUS_BERRY, STARF_BERRY,
};

fn stat(side: Side, ability: Ability, berry: Item, stat: Stat, movement: Move) -> Result<()> {
    let holder = mon(FARIGIRAF, [SPLASH]).ability(ability).hp(88).item(berry);
    let other = mon(MEW, [movement, SPLASH]);
    let mut b = battle(side, holder, other)?;
    let first = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(first.after.active(side).stage(stat), 1);
    held(&b, side, NO_ITEM)?;
    let second = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(second.before_residual.active(side).stage(stat), 1);
    let expected = if ability == CUD_CHEW { 2 } else { 1 };
    let raised = STATS.map(|s| if s == stat { expected } else { 0 });
    assert_eq!(stages(second.after.active(side)), raised);
    let third = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(stages(third.after.active(side)), raised);
    held(&b, side, NO_ITEM)
}

fn starf(side: Side, ability: Ability, roll: u8, after: [i8; 5]) -> Result<()> {
    let user = mon(FARIGIRAF, [SPLASH])
        .ability(ability)
        .hp(88)
        .item(STARF_BERRY);
    let mut b = battle(side, user, mon(MEW, [DRAGON_RAGE, SPLASH]))?;
    b.roll_in(5, 0);
    let first = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(stages(first.after.active(side)), [2, 0, 0, 0, 0]);
    b.optional_roll_in(5, roll);
    let second = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(stages(second.after.active(side)), after);
    held(&b, side, NO_ITEM)
}

fn cure(side: Side, source: Ability, berry: Item, movement: Move, status: Status) -> Result<()> {
    let user = mon(FARIGIRAF, [SPLASH]).ability(source).item(berry);
    let mut b = battle(side, user, mon(MEW, [movement, SPLASH]))?;
    b.accuracy_roll(side.other(), 0);
    let first = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(first.after.active(side).status, Healthy);
    held(&b, side, NO_ITEM)?;
    b.accuracy_roll(side.other(), 0);
    let second = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(second.before_residual.active(side).status, status);
    let expected = if source == CUD_CHEW { Healthy } else { status };
    assert_eq!(second.after.active(side).status, expected);
    assert_eq!(b.party(side, 1)?.status, expected);
    held(&b, side, NO_ITEM)
}

fn steal(side: Side, source: Ability, berry: Item, healed: u16, after: u16) -> Result<()> {
    let user = mon(FARIGIRAF, [BUG_BITE, SPLASH])
        .ability(source)
        .hp(50)
        .item(METAL_COAT);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]).item(berry))?;
    let first = play(&mut b, side, BUG_BITE, SPLASH)?;
    assert_eq!(first.after.active(side).hp, healed);
    held(&b, side.other(), NO_ITEM)?;
    held(&b, side, METAL_COAT)?;
    let second = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(second.before_residual.active(side).hp, healed);
    assert_eq!(second.after.active(side).hp, after);
    held(&b, side, METAL_COAT)
}

// Farigiraf eats its own Berry first. Bug Bite supplies the second Berry.
fn last(side: Side, own: Item, stolen: Item, first_hp: u16, last_hp: u16) -> Result<()> {
    let user = mon(FARIGIRAF, [BUG_BITE, SPLASH])
        .ability(CUD_CHEW)
        .hp(100)
        .item(own);
    let other = mon(MEW, [DRAGON_RAGE, SPLASH]).item(stolen);
    let mut b = battle(side, user, other)?;
    let first = play(&mut b, side, BUG_BITE, DRAGON_RAGE)?;
    assert_eq!(first.first, side.other());
    assert_eq!(first.after_first.active(side).item, NO_ITEM);
    assert_eq!(first.after.active(side).hp, first_hp);
    held(&b, side.other(), NO_ITEM)?;
    let second = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(second.before_residual.active(side).hp, first_hp);
    assert_eq!(second.after.active(side).hp, last_hp);
    held(&b, side, NO_ITEM)
}

both_sides!(
    repeats_apicot,
    stat(CUD_CHEW, APICOT_BERRY, SpDefense, DRAGON_RAGE)
);
both_sides!(
    repeats_liechi,
    stat(CUD_CHEW, LIECHI_BERRY, Attack, DRAGON_RAGE)
);
both_sides!(
    repeats_ganlon,
    stat(CUD_CHEW, GANLON_BERRY, Defense, DRAGON_RAGE)
);
both_sides!(
    repeats_petaya,
    stat(CUD_CHEW, PETAYA_BERRY, SpAttack, DRAGON_RAGE)
);
both_sides!(
    repeats_salac,
    stat(CUD_CHEW, SALAC_BERRY, Speed, DRAGON_RAGE)
);
both_sides!(
    repeats_kee,
    stat(CUD_CHEW, KEE_BERRY, Defense, SEISMIC_TOSS)
);
both_sides!(
    repeats_maranga,
    stat(CUD_CHEW, MARANGABERRY, SpDefense, DRAGON_RAGE)
);
both_sides!(
    repeats_rawst_for_burn,
    cure(CUD_CHEW, RAWST_BERRY, WILL_O_WISP, Burn)
);
both_sides!(
    repeats_pecha_for_poison,
    cure(CUD_CHEW, PECHA_BERRY, POISONPOWDER, Poison)
);
both_sides!(
    repeats_pecha_for_toxic,
    cure(CUD_CHEW, PECHA_BERRY, TOXIC, Toxic)
);
both_sides!(
    repeats_cheri_for_paralysis,
    cure(CUD_CHEW, CHERI_BERRY, THUNDER_WAVE, Paralysis)
);
both_sides!(
    repeats_lum_for_burn,
    cure(CUD_CHEW, LUM_BERRY, WILL_O_WISP, Burn)
);
both_sides!(
    repeats_lum_for_toxic,
    cure(CUD_CHEW, LUM_BERRY, TOXIC, Toxic)
);
both_sides!(repeats_a_stolen_figy, steal(CUD_CHEW, FIGY_BERRY, 115, 180));
both_sides!(
    repeats_a_stolen_sitrus,
    steal(CUD_CHEW, SITRUS_BERRY, 98, 146)
);
both_sides!(
    cannot_repeat_apicot,
    stat(ARMOR_TAIL, APICOT_BERRY, SpDefense, DRAGON_RAGE)
);
both_sides!(
    cannot_repeat_liechi,
    stat(ARMOR_TAIL, LIECHI_BERRY, Attack, DRAGON_RAGE)
);
both_sides!(
    cannot_repeat_ganlon,
    stat(ARMOR_TAIL, GANLON_BERRY, Defense, DRAGON_RAGE)
);
both_sides!(
    cannot_repeat_petaya,
    stat(ARMOR_TAIL, PETAYA_BERRY, SpAttack, DRAGON_RAGE)
);
both_sides!(
    cannot_repeat_salac,
    stat(ARMOR_TAIL, SALAC_BERRY, Speed, DRAGON_RAGE)
);
both_sides!(
    cannot_repeat_kee,
    stat(ARMOR_TAIL, KEE_BERRY, Defense, SEISMIC_TOSS)
);
both_sides!(
    cannot_repeat_maranga,
    stat(ARMOR_TAIL, MARANGABERRY, SpDefense, DRAGON_RAGE)
);
both_sides!(
    cannot_repeat_rawst_for_burn,
    cure(ARMOR_TAIL, RAWST_BERRY, WILL_O_WISP, Burn)
);
both_sides!(
    cannot_repeat_pecha_for_poison,
    cure(ARMOR_TAIL, PECHA_BERRY, POISONPOWDER, Poison)
);
both_sides!(
    cannot_repeat_pecha_for_toxic,
    cure(ARMOR_TAIL, PECHA_BERRY, TOXIC, Toxic)
);
both_sides!(
    cannot_repeat_cheri_for_paralysis,
    cure(ARMOR_TAIL, CHERI_BERRY, THUNDER_WAVE, Paralysis)
);
both_sides!(
    cannot_repeat_lum_for_burn,
    cure(ARMOR_TAIL, LUM_BERRY, WILL_O_WISP, Burn)
);
both_sides!(
    cannot_repeat_lum_for_toxic,
    cure(ARMOR_TAIL, LUM_BERRY, TOXIC, Toxic)
);
both_sides!(
    cannot_repeat_a_stolen_oran,
    steal(ARMOR_TAIL, ORAN_BERRY, 60, 60)
);
both_sides!(
    cannot_repeat_a_stolen_figy,
    steal(ARMOR_TAIL, FIGY_BERRY, 115, 115)
);
both_sides!(
    cannot_repeat_a_stolen_sitrus,
    steal(ARMOR_TAIL, SITRUS_BERRY, 98, 98)
);
both_sides!(
    starf_can_choose_a_different_stat,
    starf(CUD_CHEW, 2, [2, 0, 2, 0, 0])
);
both_sides!(
    starf_can_choose_the_same_stat,
    starf(CUD_CHEW, 0, [4, 0, 0, 0, 0])
);
both_sides!(
    starf_cannot_repeat_without_the_ability,
    starf(ARMOR_TAIL, 2, [2, 0, 0, 0, 0])
);
both_sides!(
    the_second_berry_is_sitrus,
    last(ORAN_BERRY, SITRUS_BERRY, 118, 166)
);

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn player_repeats_a_stolen_oran() -> Result<()> {
    steal(Player, CUD_CHEW, ORAN_BERRY, 60, 70)
}

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn player_the_second_berry_is_oran() -> Result<()> {
    last(Player, SITRUS_BERRY, ORAN_BERRY, 118, 128)
}

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn opponent_repeats_a_stolen_oran() -> Result<()> {
    steal(Opponent, CUD_CHEW, ORAN_BERRY, 60, 70)
}

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn opponent_the_second_berry_is_oran() -> Result<()> {
    last(Opponent, SITRUS_BERRY, ORAN_BERRY, 118, 128)
}
