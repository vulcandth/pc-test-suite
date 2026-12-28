use super::*;
use ability::{EARLY_BIRD, PARENTAL_BOND, SHELL_ARMOR, SKILL_LINK};

fn kicks(side: Side, first_critical: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(WOBBUFFET, [COUNTER]),
        mon(TAUROS, [DOUBLE_KICK]).ability(ability::ANGER_POINT),
    )?;
    for critical in [first_critical, !first_critical] {
        b.roll_in(24, if critical { 0 } else { 23 }).roll_in(16, 15);
    }
    let t = play(&mut b, side, COUNTER, DOUBLE_KICK)?;
    let hits = t.hits_by(side.other()).collect::<Vec<_>>();
    assert_eq!(hits.len(), 2);
    assert_eq!(
        [hits[0].critical, hits[1].critical],
        [first_critical, !first_critical]
    );
    assert_ne!(hits[0].damage(), hits[1].damage());
    answer(&t, side, 2 * hits[1].damage());
    Ok(())
}

fn icicles(side: Side, skill_link: bool) -> Result<()> {
    let ability = if skill_link { SKILL_LINK } else { SHELL_ARMOR };
    let other = mon(CLOYSTER, [ICICLE_SPEAR]).level(30).ability(ability);
    let mut b = battle(side, mon(WOBBUFFET, [COUNTER]), other)?;
    let count = if skill_link { 5 } else { 2 };
    if !skill_link {
        b.roll_in(6, 0);
    }
    for i in 1..=count {
        b.roll_in(24, if i == count { 0 } else { 23 })
            .roll_in(16, 15);
    }
    let t = play(&mut b, side, COUNTER, ICICLE_SPEAR)?;
    let hits = t.hits_by(side.other()).collect::<Vec<_>>();
    assert_eq!(hits.len(), count);
    assert!(hits[count - 1].damage() > hits[0].damage());
    answer(&t, side, 2 * hits[count - 1].damage());
    Ok(())
}

fn bond_attack(
    side: Side,
    reply: Move,
    attack: Move,
    ability: Ability,
    count: usize,
) -> Result<()> {
    let other = mon(KANGASKHAN, [attack]).level(35).ability(ability);
    let mut b = battle(side, mon(WOBBUFFET, [reply]), other)?;
    let fixed = matches!(attack, SEISMIC_TOSS | DRAGON_RAGE);
    if !fixed {
        for _ in 0..count {
            b.roll_in(24, 23).roll_in(16, 15);
        }
    }
    let t = play(&mut b, side, reply, attack)?;
    let hits = t.hits_by(side.other()).collect::<Vec<_>>();
    assert_eq!(hits.len(), count);
    let last = hits[count - 1].damage();
    assert!(last > 0);
    if count == 2 {
        if fixed {
            assert_eq!(last, hits[0].damage());
        } else {
            assert!(last < hits[0].damage());
        }
    }
    answer(&t, side, 2 * last);
    Ok(())
}

fn bond_reply(side: Side, reply: Move, attack: Move, ability: Ability, count: usize) -> Result<()> {
    let user = mon(KANGASKHAN, [reply]).ability(ability);
    let mut b = battle(side, user, mon(SNORLAX, [attack]))?;
    let t = play(&mut b, side, reply, attack)?;
    let loss = one_hit(&t, side);
    assert!(loss > 0);
    let hits = t.hits_by(side).map(Hit::damage).collect::<Vec<_>>();
    assert_eq!(hits, vec![2 * loss; count]);
    Ok(())
}

both_sides!(
    counter_uses_the_second_kick_after_a_critical_hit,
    kicks(true)
);
both_sides!(
    counter_uses_the_second_kick_when_it_is_critical,
    kicks(false)
);
both_sides!(counter_uses_the_last_of_two_icicles, icicles(false));
both_sides!(counter_uses_the_last_of_five_icicles, icicles(true));
both_sides!(
    parental_bond_on_tackle_returns_only_the_last_hit,
    bond_attack(COUNTER, TACKLE, PARENTAL_BOND, 2)
);
both_sides!(
    early_bird_on_tackle_returns_the_single_hit,
    bond_attack(COUNTER, TACKLE, EARLY_BIRD, 1)
);
both_sides!(
    parental_bond_on_water_gun_returns_only_the_last_hit,
    bond_attack(MIRROR_COAT, WATER_GUN, PARENTAL_BOND, 2)
);
both_sides!(
    early_bird_on_water_gun_returns_the_single_hit,
    bond_attack(MIRROR_COAT, WATER_GUN, EARLY_BIRD, 1)
);
both_sides!(
    parental_bond_on_seismic_toss_returns_only_the_last_hit,
    bond_attack(COUNTER, SEISMIC_TOSS, PARENTAL_BOND, 2)
);
both_sides!(
    early_bird_on_seismic_toss_returns_the_single_hit,
    bond_attack(COUNTER, SEISMIC_TOSS, EARLY_BIRD, 1)
);
both_sides!(
    parental_bond_repeats_counter_at_the_same_damage,
    bond_reply(COUNTER, SEISMIC_TOSS, PARENTAL_BOND, 2)
);
both_sides!(
    early_bird_uses_counter_once,
    bond_reply(COUNTER, SEISMIC_TOSS, EARLY_BIRD, 1)
);
both_sides!(
    parental_bond_on_dragon_rage_returns_only_the_last_hit,
    bond_attack(MIRROR_COAT, DRAGON_RAGE, PARENTAL_BOND, 2)
);
both_sides!(
    early_bird_on_dragon_rage_returns_the_single_hit,
    bond_attack(MIRROR_COAT, DRAGON_RAGE, EARLY_BIRD, 1)
);
both_sides!(
    parental_bond_repeats_mirror_coat_at_the_same_damage,
    bond_reply(MIRROR_COAT, DRAGON_RAGE, PARENTAL_BOND, 2)
);
both_sides!(
    early_bird_uses_mirror_coat_once,
    bond_reply(MIRROR_COAT, DRAGON_RAGE, EARLY_BIRD, 1)
);
