use super::*;
use Source::*;
use ability::{
    GUTS, INNER_FOCUS, INSOMNIA, LEVITATE, RUN_AWAY, SERENE_GRACE, SHIELD_DUST, STEADFAST, STENCH,
};
use item::{COVERT_CLOAK, KINGS_ROCK, NO_ITEM, RAZOR_FANG};

#[derive(Clone, Copy)]
enum Source {
    Headbutt,
    KingsRock,
    RazorFang,
    Stench,
    GraceRock,
    GraceFang,
}

impl Source {
    fn attacker(self) -> (Mon, Move) {
        let (species, ability, item, attack) = match self {
            Headbutt => (KOFFING, LEVITATE, NO_ITEM, HEADBUTT),
            KingsRock => (KOFFING, LEVITATE, KINGS_ROCK, TACKLE),
            RazorFang => (KOFFING, LEVITATE, RAZOR_FANG, TACKLE),
            Stench => (KOFFING, STENCH, NO_ITEM, TACKLE),
            GraceRock => (SYLVEON, SERENE_GRACE, KINGS_ROCK, TACKLE),
            GraceFang => (SYLVEON, SERENE_GRACE, RAZOR_FANG, TACKLE),
        };
        (
            mon(species, [attack, SPLASH]).ability(ability).item(item),
            attack,
        )
    }
}

fn hit(side: Side, source: Source, target: Mon, chance: u8, flinch: bool, speed: i8) -> Result<()> {
    let (attacker, movement) = source.attacker();
    let mut b = builder(side, target, attacker)
        .stage(side.other(), Speed, 4)
        .start()?;
    b.roll_in(24, 23)
        .accuracy_roll(side.other(), 0)
        .optional_roll_in(100, chance);
    let t = play(&mut b, side, SWORDS_DANCE, movement)?;
    assert_eq!(t.first, side.other());
    assert!(t.hits[0].damage() > 0);
    let user = t.after.active(side);
    assert_eq!(t.messages.contains("flinched!"), flinch);
    assert_eq!(user.stage(Attack), if flinch { 0 } else { 2 });
    assert_eq!(user.stage(Speed), speed);
    assert_eq!(
        user.pp(SWORDS_DANCE),
        t.before.active(side).pp(SWORDS_DANCE) - u8::from(!flinch)
    );
    if flinch {
        assert_eq!(t.optional_ranges, [(100, chance)]);
    }
    Ok(())
}

fn cloak(side: Side, source: Source, item: Item, chance: u8, flinch: bool) -> Result<()> {
    hit(
        side,
        source,
        mon(EEVEE, [SWORDS_DANCE]).item(item),
        chance,
        flinch,
        0,
    )
}

fn ability(
    side: Side,
    source: Source,
    ability: Ability,
    chance: u8,
    flinch: bool,
    speed: i8,
) -> Result<()> {
    let species = match ability {
        SHIELD_DUST | RUN_AWAY => CATERPIE,
        INNER_FOCUS | INSOMNIA => DROWZEE,
        STEADFAST | GUTS => MACHOP,
        _ => unreachable!(),
    };
    hit(
        side,
        source,
        mon(species, [SWORDS_DANCE]).ability(ability),
        chance,
        flinch,
        speed,
    )
}

#[test]
fn player_headbutt_fails_against_covert_cloak_on_29() -> Result<()> {
    cloak(Player, Headbutt, COVERT_CLOAK, 29, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn player_kings_rock_fails_against_covert_cloak_on_9() -> Result<()> {
    cloak(Player, KingsRock, COVERT_CLOAK, 9, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn player_razor_fang_fails_against_covert_cloak_on_9() -> Result<()> {
    cloak(Player, RazorFang, COVERT_CLOAK, 9, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn player_stench_fails_against_covert_cloak_on_9() -> Result<()> {
    cloak(Player, Stench, COVERT_CLOAK, 9, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn player_serene_grace_with_kings_rock_fails_against_covert_cloak_on_19() -> Result<()> {
    cloak(Player, GraceRock, COVERT_CLOAK, 19, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn player_serene_grace_with_razor_fang_fails_against_covert_cloak_on_19() -> Result<()> {
    cloak(Player, GraceFang, COVERT_CLOAK, 19, false)
}

#[test]
fn opponent_headbutt_fails_against_covert_cloak_on_29() -> Result<()> {
    cloak(Opponent, Headbutt, COVERT_CLOAK, 29, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn opponent_kings_rock_fails_against_covert_cloak_on_9() -> Result<()> {
    cloak(Opponent, KingsRock, COVERT_CLOAK, 9, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn opponent_razor_fang_fails_against_covert_cloak_on_9() -> Result<()> {
    cloak(Opponent, RazorFang, COVERT_CLOAK, 9, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn opponent_stench_fails_against_covert_cloak_on_9() -> Result<()> {
    cloak(Opponent, Stench, COVERT_CLOAK, 9, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn opponent_serene_grace_with_kings_rock_fails_against_covert_cloak_on_19() -> Result<()> {
    cloak(Opponent, GraceRock, COVERT_CLOAK, 19, false)
}

#[test]
#[ignore = "A flinch bypasses Covert Cloak. See docs/regressions.md."]
fn opponent_serene_grace_with_razor_fang_fails_against_covert_cloak_on_19() -> Result<()> {
    cloak(Opponent, GraceFang, COVERT_CLOAK, 19, false)
}
both_sides!(
    headbutt_without_a_cloak_on_29,
    cloak(Headbutt, NO_ITEM, 29, true)
);
both_sides!(
    headbutt_without_a_cloak_on_30,
    cloak(Headbutt, NO_ITEM, 30, false)
);
both_sides!(
    headbutt_cannot_flinch_shield_dust_on_29,
    ability(Headbutt, SHIELD_DUST, 29, false, 0)
);
both_sides!(
    headbutt_flinches_run_away_on_29,
    ability(Headbutt, RUN_AWAY, 29, true, 0)
);
both_sides!(
    headbutt_cannot_flinch_inner_focus_on_29,
    ability(Headbutt, INNER_FOCUS, 29, false, 0)
);
both_sides!(
    headbutt_flinches_insomnia_on_29,
    ability(Headbutt, INSOMNIA, 29, true, 0)
);
both_sides!(
    headbutt_flinches_steadfast_on_29,
    ability(Headbutt, STEADFAST, 29, true, 1)
);
both_sides!(
    headbutt_does_not_activate_steadfast_on_30,
    ability(Headbutt, STEADFAST, 30, false, 0)
);
both_sides!(
    headbutt_flinches_guts_on_29,
    ability(Headbutt, GUTS, 29, true, 0)
);
both_sides!(
    kings_rock_without_a_cloak_on_9,
    cloak(KingsRock, NO_ITEM, 9, true)
);
both_sides!(
    kings_rock_without_a_cloak_on_10,
    cloak(KingsRock, NO_ITEM, 10, false)
);
both_sides!(
    kings_rock_cannot_flinch_shield_dust_on_9,
    ability(KingsRock, SHIELD_DUST, 9, false, 0)
);
both_sides!(
    kings_rock_flinches_run_away_on_9,
    ability(KingsRock, RUN_AWAY, 9, true, 0)
);
both_sides!(
    kings_rock_cannot_flinch_inner_focus_on_9,
    ability(KingsRock, INNER_FOCUS, 9, false, 0)
);
both_sides!(
    kings_rock_flinches_insomnia_on_9,
    ability(KingsRock, INSOMNIA, 9, true, 0)
);
both_sides!(
    kings_rock_flinches_steadfast_on_9,
    ability(KingsRock, STEADFAST, 9, true, 1)
);
both_sides!(
    kings_rock_does_not_activate_steadfast_on_10,
    ability(KingsRock, STEADFAST, 10, false, 0)
);
both_sides!(
    kings_rock_flinches_guts_on_9,
    ability(KingsRock, GUTS, 9, true, 0)
);
both_sides!(
    razor_fang_without_a_cloak_on_9,
    cloak(RazorFang, NO_ITEM, 9, true)
);
both_sides!(
    razor_fang_without_a_cloak_on_10,
    cloak(RazorFang, NO_ITEM, 10, false)
);
both_sides!(
    razor_fang_cannot_flinch_shield_dust_on_9,
    ability(RazorFang, SHIELD_DUST, 9, false, 0)
);
both_sides!(
    razor_fang_flinches_run_away_on_9,
    ability(RazorFang, RUN_AWAY, 9, true, 0)
);
both_sides!(
    razor_fang_cannot_flinch_inner_focus_on_9,
    ability(RazorFang, INNER_FOCUS, 9, false, 0)
);
both_sides!(
    razor_fang_flinches_insomnia_on_9,
    ability(RazorFang, INSOMNIA, 9, true, 0)
);
both_sides!(
    razor_fang_flinches_steadfast_on_9,
    ability(RazorFang, STEADFAST, 9, true, 1)
);
both_sides!(
    razor_fang_does_not_activate_steadfast_on_10,
    ability(RazorFang, STEADFAST, 10, false, 0)
);
both_sides!(
    razor_fang_flinches_guts_on_9,
    ability(RazorFang, GUTS, 9, true, 0)
);
both_sides!(stench_without_a_cloak_on_9, cloak(Stench, NO_ITEM, 9, true));
both_sides!(
    stench_without_a_cloak_on_10,
    cloak(Stench, NO_ITEM, 10, false)
);
both_sides!(
    stench_cannot_flinch_shield_dust_on_9,
    ability(Stench, SHIELD_DUST, 9, false, 0)
);
both_sides!(
    stench_flinches_run_away_on_9,
    ability(Stench, RUN_AWAY, 9, true, 0)
);
both_sides!(
    stench_cannot_flinch_inner_focus_on_9,
    ability(Stench, INNER_FOCUS, 9, false, 0)
);
both_sides!(
    stench_flinches_insomnia_on_9,
    ability(Stench, INSOMNIA, 9, true, 0)
);
both_sides!(
    stench_flinches_steadfast_on_9,
    ability(Stench, STEADFAST, 9, true, 1)
);
both_sides!(
    stench_does_not_activate_steadfast_on_10,
    ability(Stench, STEADFAST, 10, false, 0)
);
both_sides!(stench_flinches_guts_on_9, ability(Stench, GUTS, 9, true, 0));
both_sides!(
    serene_grace_with_kings_rock_without_a_cloak_on_19,
    cloak(GraceRock, NO_ITEM, 19, true)
);
both_sides!(
    serene_grace_with_kings_rock_without_a_cloak_on_20,
    cloak(GraceRock, NO_ITEM, 20, false)
);
both_sides!(
    serene_grace_with_razor_fang_without_a_cloak_on_19,
    cloak(GraceFang, NO_ITEM, 19, true)
);
both_sides!(
    serene_grace_with_razor_fang_without_a_cloak_on_20,
    cloak(GraceFang, NO_ITEM, 20, false)
);

// A hit on a substitute can break it. The attack still did not hit the member.
fn substitute(side: Side, source: Source, breaks: bool) -> Result<()> {
    let (attacker, movement) = source.attacker();
    let target = mon(EEVEE, [SUBSTITUTE, SWORDS_DANCE]);
    let mut b = builder(side, target, attacker)
        .stage(side.other(), Speed, 4)
        .stage(side.other(), Attack, if breaks { 4 } else { -4 })
        .start()?;
    play(&mut b, side, SUBSTITUTE, SPLASH)?;
    b.roll_in(24, 23)
        .roll_in(16, 15)
        .accuracy_roll(side.other(), 0)
        .optional_roll_in(100, 0);
    let t = play(&mut b, side, SWORDS_DANCE, movement)?;
    assert_eq!(t.first, side.other());
    assert!(t.hits[0].substitute_damage() > 0);
    let after = t.after.active(side);
    assert_eq!(after.behind_substitute(), !breaks);
    assert_eq!(after.hp, t.before.active(side).hp);
    assert_eq!(after.stage(Attack), 2);
    t.messages.assert_absent("flinched!");
    Ok(())
}

#[test]
fn player_headbutt_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Player, Headbutt, true)
}

#[test]
fn player_headbutt_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Player, Headbutt, false)
}

#[test]
#[ignore = "The hit that breaks a substitute also causes a flinch. See docs/regressions.md."]
fn player_kings_rock_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Player, KingsRock, true)
}

#[test]
fn player_kings_rock_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Player, KingsRock, false)
}

#[test]
#[ignore = "The hit that breaks a substitute also causes a flinch. See docs/regressions.md."]
fn player_razor_fang_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Player, RazorFang, true)
}

#[test]
fn player_razor_fang_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Player, RazorFang, false)
}

#[test]
#[ignore = "The hit that breaks a substitute also causes a flinch. See docs/regressions.md."]
fn player_stench_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Player, Stench, true)
}

#[test]
fn player_stench_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Player, Stench, false)
}

#[test]
fn opponent_headbutt_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Opponent, Headbutt, true)
}

#[test]
fn opponent_headbutt_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Opponent, Headbutt, false)
}

#[test]
#[ignore = "The hit that breaks a substitute also causes a flinch. See docs/regressions.md."]
fn opponent_kings_rock_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Opponent, KingsRock, true)
}

#[test]
fn opponent_kings_rock_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Opponent, KingsRock, false)
}

#[test]
#[ignore = "The hit that breaks a substitute also causes a flinch. See docs/regressions.md."]
fn opponent_razor_fang_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Opponent, RazorFang, true)
}

#[test]
fn opponent_razor_fang_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Opponent, RazorFang, false)
}

#[test]
#[ignore = "The hit that breaks a substitute also causes a flinch. See docs/regressions.md."]
fn opponent_stench_cannot_flinch_through_a_broken_substitute() -> Result<()> {
    substitute(Opponent, Stench, true)
}

#[test]
fn opponent_stench_cannot_flinch_through_an_intact_substitute() -> Result<()> {
    substitute(Opponent, Stench, false)
}
