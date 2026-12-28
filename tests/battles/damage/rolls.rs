use super::*;

// Level 100, power 80, offense 236 and defense 120 give 134 HP before the roll.
// Each of the 16 integers from 85 to 100 gives a different result.
fn hit(side: Side, roll: u8, expected: u16) -> Result<()> {
    let attacker = mon(MEW, [DRAGON_CLAW, POWER_GEM]).level(100);
    let target = mon(MEW, [SPLASH]);
    let (mut b, p, o, victim) = match side {
        Player => (
            Battle::new(attacker, target)?,
            DRAGON_CLAW,
            SPLASH,
            Opponent,
        ),
        Opponent => (Battle::new(target, attacker)?, SPLASH, POWER_GEM, Player),
    };
    let t = b.roll_in(24, 23).roll_in(16, roll).turn(p, o)?;
    assert_eq!(
        t.before.active(victim).hp - t.after_first.active(victim).hp,
        expected
    );
    Ok(())
}

macro_rules! roll {
    ($name:ident,$index:expr,$loss:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn physical_damage() -> Result<()> {
                hit(Player, $index, $loss)
            }
            #[test]
            fn special_damage() -> Result<()> {
                hit(Opponent, $index, $loss)
            }
        }
    };
}

roll!(percent_85, 0, 113);
roll!(percent_86, 1, 115);
roll!(percent_87, 2, 116);
roll!(percent_88, 3, 117);
roll!(percent_89, 4, 119);
roll!(percent_90, 5, 120);
roll!(percent_91, 6, 121);
roll!(percent_92, 7, 123);
roll!(percent_93, 8, 124);
roll!(percent_94, 9, 125);
roll!(percent_95, 10, 127);
roll!(percent_96, 11, 128);
roll!(percent_97, 12, 129);
roll!(percent_98, 13, 131);
roll!(percent_99, 14, 132);
roll!(percent_100, 15, 134);

#[test]
fn a_resisted_hit_still_deals_one_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [TACKLE]).level(1),
        mon(STEELIX, [SPLASH]).level(100),
    )?;
    let t = b.roll_in(24, 23).turn(TACKLE, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 1);
    Ok(())
}

#[test]
fn an_immunity_blocks_even_one_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [TACKLE]).level(1),
        mon(GASTLY, [SPLASH]).level(100),
    )?;
    let t = b.turn(TACKLE, SPLASH)?;
    assert_eq!(t.before.opponent.hp, t.after.opponent.hp);
    Ok(())
}

#[test]
fn the_lowest_roll_can_reduce_two_hp_to_one() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]).level(1), mon(MEW, [SPLASH]).level(100))?;
    let t = b.roll_in(24, 23).roll_in(16, 0).turn(TACKLE, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 1);
    Ok(())
}

#[test]
fn the_highest_roll_keeps_two_hp() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]).level(1), mon(MEW, [SPLASH]).level(100))?;
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(TACKLE, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 2);
    Ok(())
}
