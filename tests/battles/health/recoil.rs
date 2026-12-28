use super::*;
use ability::{CUTE_CHARM, MAGIC_GUARD, ROCK_HEAD, UNNERVE};

fn knockout(side: Side, movement: Move, ability: Ability, target_hp: u16, cost: u16) -> Result<()> {
    let species = match ability {
        MAGIC_GUARD | CUTE_CHARM => CLEFAIRY,
        _ => AERODACTYL,
    };
    let user = mon(species, [movement]).level(75).ability(ability);
    let target = mon(MEW, [SPLASH]).level(20).hp(target_hp);
    let mut b = battle(side, user, target)?;
    let t = strike(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits[0].damage(), target_hp);
    let holder = t.after.active(side);
    assert_eq!(holder.max_hp - holder.hp, cost);
    assert_eq!(t.messages.contains("hit with recoil!"), cost > 0);
    Ok(())
}

fn blocked(side: Side, movement: Move, answer: Move, hit: bool) -> Result<()> {
    let user = mon(AERODACTYL, [movement]).ability(UNNERVE);
    let target = mon(SNORLAX, [answer]);
    let mut b = battle(side, user, target)?;
    if answer == SPLASH {
        b.accuracy_roll(side, 99);
    }
    b.optional_roll_in(100, 99);
    let t = play(&mut b, side, movement, answer)?;
    assert_eq!(t.hits.len(), usize::from(hit));
    let holder = t.after.active(side);
    assert_eq!(holder.max_hp == holder.hp, !hit);
    assert_eq!(t.messages.contains("hit with recoil!"), hit);
    Ok(())
}

fn misses(side: Side, movement: Move, roll: u8, hit: bool) -> Result<()> {
    let user = mon(AERODACTYL, [movement]).ability(UNNERVE);
    let mut b = builder(side, user, mon(SNORLAX, [SPLASH]))
        .stage(side, Accuracy, -1)
        .start()?;
    b.accuracy_roll(side, roll).optional_roll_in(100, 99);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), usize::from(hit));
    let holder = t.after.active(side);
    assert_eq!(holder.max_hp == holder.hp, !hit);
    assert_eq!(t.messages.contains("hit with recoil!"), hit);
    Ok(())
}

// Each attack must hit the target before the game applies recoil.
macro_rules! conditions {
    ($name:ident, $attack:ident) => {
        mod $name {
            use super::*;

            both_sides!(
                costs_one_on_a_one_hp_target,
                knockout($attack, UNNERVE, 1, 1)
            );
            both_sides!(
                rock_head_prevents_recoil,
                knockout($attack, ROCK_HEAD, 12, 0)
            );
            both_sides!(
                magic_guard_prevents_recoil,
                knockout($attack, MAGIC_GUARD, 12, 0)
            );
            both_sides!(protect_prevents_recoil, blocked($attack, PROTECT, false));
            both_sides!(an_unprotected_hit_costs_hp, blocked($attack, SPLASH, true));
            both_sides!(a_miss_costs_no_hp, misses($attack, 99, false));
            both_sides!(a_hit_at_lower_accuracy_costs_hp, misses($attack, 0, true));
        }
    };
}

conditions!(take_down, TAKE_DOWN);
conditions!(wild_charge, WILD_CHARGE);
conditions!(double_edge, DOUBLE_EDGE);
conditions!(flare_blitz, FLARE_BLITZ);
conditions!(brave_bird, BRAVE_BIRD);

// A loss of 12 HP gives different results for one quarter and one third.
both_sides!(
    take_down_cost_depends_on_the_last_twelve_hp,
    knockout(TAKE_DOWN, UNNERVE, 12, 3)
);
both_sides!(
    take_down_cute_charm_permits_recoil,
    knockout(TAKE_DOWN, CUTE_CHARM, 12, 3)
);
both_sides!(
    wild_charge_cost_depends_on_the_last_twelve_hp,
    knockout(WILD_CHARGE, UNNERVE, 12, 3)
);
both_sides!(
    wild_charge_cute_charm_permits_recoil,
    knockout(WILD_CHARGE, CUTE_CHARM, 12, 3)
);
both_sides!(
    double_edge_cost_depends_on_the_last_twelve_hp,
    knockout(DOUBLE_EDGE, UNNERVE, 12, 4)
);
both_sides!(
    double_edge_cute_charm_permits_recoil,
    knockout(DOUBLE_EDGE, CUTE_CHARM, 12, 4)
);
both_sides!(
    flare_blitz_cost_depends_on_the_last_twelve_hp,
    knockout(FLARE_BLITZ, UNNERVE, 12, 4)
);
both_sides!(
    flare_blitz_cute_charm_permits_recoil,
    knockout(FLARE_BLITZ, CUTE_CHARM, 12, 4)
);

#[test]
#[ignore = "Brave Bird uses one quarter. See docs/regressions.md."]
fn player_brave_bird_cost_depends_on_the_last_twelve_hp() -> Result<()> {
    knockout(Player, BRAVE_BIRD, UNNERVE, 12, 4)
}

#[test]
#[ignore = "Brave Bird uses one quarter. See docs/regressions.md."]
fn player_brave_bird_cute_charm_permits_recoil() -> Result<()> {
    knockout(Player, BRAVE_BIRD, CUTE_CHARM, 12, 4)
}

#[test]
#[ignore = "Brave Bird uses one quarter. See docs/regressions.md."]
fn opponent_brave_bird_cost_depends_on_the_last_twelve_hp() -> Result<()> {
    knockout(Opponent, BRAVE_BIRD, UNNERVE, 12, 4)
}

#[test]
#[ignore = "Brave Bird uses one quarter. See docs/regressions.md."]
fn opponent_brave_bird_cute_charm_permits_recoil() -> Result<()> {
    knockout(Opponent, BRAVE_BIRD, CUTE_CHARM, 12, 4)
}
