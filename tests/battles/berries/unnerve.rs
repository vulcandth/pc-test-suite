use super::*;
use Status::{Burn, Healthy, Poison, Toxic};
use ability::{ROCK_HEAD, UNNERVE};
use item::{
    LANSAT_BERRY, LEPPA_BERRY, LIECHI_BERRY, LUM_BERRY, ORAN_BERRY, PECHA_BERRY, RAWST_BERRY,
    SITRUS_BERRY,
};

fn pair(movement: Move) -> [Mon; 2] {
    [
        mon(AERODACTYL, [movement, SPLASH]).ability(UNNERVE),
        mon(AERODACTYL, [SPLASH]).ability(ROCK_HEAD),
    ]
}

fn leave(b: &mut Battle, side: Side, changes: bool) -> Result<Turn> {
    let t = if changes {
        play(b, side, SPLASH, switch(2))?
    } else {
        play(b, side, SPLASH, SPLASH)?
    };
    assert_eq!(t.first, side.other());
    assert_eq!(
        t.after_first.active(side.other()).ability,
        if changes { ROCK_HEAD } else { UNNERVE }
    );
    Ok(t)
}

// Check the holder before it performs its action.
fn health(side: Side, berry: Item, changes: bool, expected: u16) -> Result<()> {
    let holder = mon(EEVEE, [SPLASH]).item(berry).hp(100);
    let mut b = battle(side, holder, pair(DRAGON_RAGE))?;
    let first = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(first.after.active(side).hp, 60);
    held(&b, side, berry)?;
    let second = leave(&mut b, side, changes)?;
    assert_eq!(second.after_first.active(side).hp, expected);
    assert_eq!(second.after.active(side).hp, expected);
    held(&b, side, if changes { NO_ITEM } else { berry })
}

fn low(side: Side, berry: Item, changes: bool) -> Result<()> {
    let holder = mon(EEVEE, [SPLASH]).item(berry).hp(72);
    let mut b = battle(side, holder, pair(DRAGON_RAGE))?;
    let first = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(first.after.active(side).hp, 32);
    held(&b, side, berry)?;
    let second = leave(&mut b, side, changes)?;
    let user = second.after_first.active(side);
    assert_eq!(user.focused(), changes && berry == LANSAT_BERRY);
    assert_eq!(
        user.stage(Attack),
        i8::from(changes && berry == LIECHI_BERRY)
    );
    held(&b, side, if changes { NO_ITEM } else { berry })
}

fn cure(side: Side, berry: Item, movement: Move, status: Status, changes: bool) -> Result<()> {
    let holder = mon(EEVEE, [SPLASH]).item(berry);
    let mut b = battle(side, holder, pair(movement))?;
    b.accuracy_roll(side.other(), 0);
    let first = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(first.after.active(side).status, status);
    held(&b, side, berry)?;
    let second = leave(&mut b, side, changes)?;
    assert_eq!(
        second.after_first.active(side).status,
        if changes { Healthy } else { status }
    );
    held(&b, side, if changes { NO_ITEM } else { berry })
}

fn pp(side: Side, changes: bool) -> Result<()> {
    let holder = mon(EEVEE, [AMNESIA, SPLASH])
        .item(LEPPA_BERRY)
        .pp(AMNESIA, 1);
    let mut b = battle(side, holder, pair(GROWL))?;
    let first = play(&mut b, side, AMNESIA, SPLASH)?;
    assert_eq!(first.after.active(side).pp(AMNESIA), 0);
    held(&b, side, LEPPA_BERRY)?;
    let second = leave(&mut b, side, changes)?;
    assert_eq!(
        second.after_first.active(side).pp(AMNESIA),
        if changes { 10 } else { 0 }
    );
    held(&b, side, if changes { NO_ITEM } else { LEPPA_BERRY })
}

fn defeat(side: Side, berry: Item, hp: u16, expected: u16) -> Result<()> {
    let holder = mon(EEVEE, [SPLASH, DRAGON_RAGE]).item(berry).hp(100);
    let user = mon(AERODACTYL, [DRAGON_RAGE, SPLASH])
        .ability(UNNERVE)
        .hp(hp);
    let mut b = battle(side, holder, user)?;
    play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    held(&b, side, berry)?;
    let second = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    assert_eq!(second.after.active(side.other()).hp, hp - 40);
    assert_eq!(second.after.active(side).hp, expected);
    held(&b, side, if hp == 40 { NO_ITEM } else { berry })
}

fn explosion(side: Side, answer: Move, expected: u16, kept: Item) -> Result<()> {
    let holder = mon(EEVEE, [GROWL, answer]).item(ORAN_BERRY).hp(100);
    let user = mon(AERODACTYL, [DRAGON_RAGE, EXPLOSION]).ability(UNNERVE);
    let mut b = battle(side, holder, user)?;
    play(&mut b, side, GROWL, DRAGON_RAGE)?;
    held(&b, side, ORAN_BERRY)?;
    let t = play(&mut b, side, answer, EXPLOSION)?;
    assert_eq!(t.after.active(side.other()).hp, 0);
    assert_eq!(t.after.active(side).hp, expected);
    held(&b, side, kept)
}

both_sides!(a_switch_releases_oran, health(ORAN_BERRY, true, 70));
both_sides!(defeating_unnerve_releases_oran, defeat(ORAN_BERRY, 40, 70));
both_sides!(a_switch_releases_sitrus, health(SITRUS_BERRY, true, 92));
both_sides!(
    defeating_unnerve_releases_sitrus,
    defeat(SITRUS_BERRY, 40, 92)
);
both_sides!(a_switch_releases_lansat, low(LANSAT_BERRY, true));
both_sides!(a_switch_releases_liechi, low(LIECHI_BERRY, true));
both_sides!(
    a_switch_releases_rawst_for_burn,
    cure(RAWST_BERRY, WILL_O_WISP, Burn, true)
);
both_sides!(
    a_switch_releases_pecha_for_poison,
    cure(PECHA_BERRY, POISONPOWDER, Poison, true)
);
both_sides!(
    a_switch_releases_pecha_for_toxic,
    cure(PECHA_BERRY, TOXIC, Toxic, true)
);
both_sides!(
    a_switch_releases_lum_for_burn,
    cure(LUM_BERRY, WILL_O_WISP, Burn, true)
);
both_sides!(a_switch_releases_leppa, pp(true));
both_sides!(staying_blocks_oran, health(ORAN_BERRY, false, 60));
both_sides!(unnerve_at_one_hp_blocks_oran, defeat(ORAN_BERRY, 41, 60));
both_sides!(staying_blocks_sitrus, health(SITRUS_BERRY, false, 60));
both_sides!(
    unnerve_at_one_hp_blocks_sitrus,
    defeat(SITRUS_BERRY, 41, 60)
);
both_sides!(staying_blocks_lansat, low(LANSAT_BERRY, false));
both_sides!(staying_blocks_liechi, low(LIECHI_BERRY, false));
both_sides!(
    staying_blocks_rawst_for_burn,
    cure(RAWST_BERRY, WILL_O_WISP, Burn, false)
);
both_sides!(
    staying_blocks_pecha_for_poison,
    cure(PECHA_BERRY, POISONPOWDER, Poison, false)
);
both_sides!(
    staying_blocks_pecha_for_toxic,
    cure(PECHA_BERRY, TOXIC, Toxic, false)
);
both_sides!(
    staying_blocks_lum_for_burn,
    cure(LUM_BERRY, WILL_O_WISP, Burn, false)
);
both_sides!(staying_blocks_leppa, pp(false));
both_sides!(
    explosion_releases_oran_before_protect_ends,
    explosion(PROTECT, 70, NO_ITEM)
);

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn player_explosion_releases_oran_before_endure_takes_damage() -> Result<()> {
    explosion(Player, ENDURE, 1, NO_ITEM)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn player_explosion_releases_oran_before_lethal_damage() -> Result<()> {
    explosion(Player, SPLASH, 0, NO_ITEM)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn opponent_explosion_releases_oran_before_endure_takes_damage() -> Result<()> {
    explosion(Opponent, ENDURE, 1, NO_ITEM)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn opponent_explosion_releases_oran_before_lethal_damage() -> Result<()> {
    explosion(Opponent, SPLASH, 0, NO_ITEM)
}
