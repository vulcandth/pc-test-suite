use super::*;

// Each level band adds one successful value to the range from 0 to 19.
fn check(level: u8, roll: u8, expected: Item) -> Result<()> {
    let mut b = victory([lead(), collector(HONEY_GATHER, level)])?;
    b.roll_in(20, roll).finish()?;
    let [check] = b.reward_checks() else {
        panic!("expected one Honey Gather check")
    };
    assert_eq!(
        (check.slot, check.ability, check.limit, check.roll),
        (2, HONEY_GATHER, 20, roll)
    );
    let holder = b.party(Player, 2)?;
    assert_eq!(holder.level, level);
    assert_eq!(holder.item, expected);
    Ok(())
}

// The two controls can surround a separate failure at the same level.
macro_rules! controls {
    ($name:ident,$level:literal,$pass:literal,$miss:literal) => {
        mod $name {
            use super::*;
            #[test]
            fn lower_roll_gives_honey() -> Result<()> {
                check($level, $pass, SWEET_HONEY)
            }
            #[test]
            fn higher_roll_leaves_the_slot_empty() -> Result<()> {
                check($level, $miss, NO_ITEM)
            }
        }
    };
}

#[test]
fn level_001_gets_nothing_on_roll_1() -> Result<()> {
    check(1, 1, NO_ITEM)
}

controls!(level_002, 2, 0, 1);
controls!(level_010, 10, 0, 1);
controls!(level_011, 11, 0, 2);
controls!(level_013, 13, 1, 2);
controls!(level_020, 20, 1, 2);
controls!(level_021, 21, 1, 3);
controls!(level_024, 24, 2, 3);
controls!(level_030, 30, 2, 3);
controls!(level_031, 31, 2, 4);
controls!(level_035, 35, 3, 4);
controls!(level_040, 40, 3, 4);
controls!(level_041, 41, 3, 5);
controls!(level_046, 46, 4, 5);
controls!(level_050, 50, 4, 5);
controls!(level_051, 51, 4, 6);
controls!(level_057, 57, 5, 6);
controls!(level_060, 60, 5, 6);
controls!(level_061, 61, 5, 7);
controls!(level_068, 68, 6, 7);
controls!(level_070, 70, 6, 7);
controls!(level_071, 71, 6, 8);
controls!(level_079, 79, 7, 8);
controls!(level_080, 80, 7, 8);
controls!(level_081, 81, 7, 9);
controls!(level_090, 90, 8, 9);
controls!(level_091, 91, 8, 10);
controls!(level_100, 100, 8, 10);

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_001_gets_honey_on_roll_0() -> Result<()> {
    check(1, 0, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_011_gets_honey_on_roll_1() -> Result<()> {
    check(11, 1, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_021_gets_honey_on_roll_2() -> Result<()> {
    check(21, 2, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_031_gets_honey_on_roll_3() -> Result<()> {
    check(31, 3, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_041_gets_honey_on_roll_4() -> Result<()> {
    check(41, 4, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_051_gets_honey_on_roll_5() -> Result<()> {
    check(51, 5, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_061_gets_honey_on_roll_6() -> Result<()> {
    check(61, 6, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_071_gets_honey_on_roll_7() -> Result<()> {
    check(71, 7, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_081_gets_honey_on_roll_8() -> Result<()> {
    check(81, 8, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_091_gets_honey_on_roll_9() -> Result<()> {
    check(91, 9, SWEET_HONEY)
}

#[test]
#[ignore = "Honey Gather requires a quotient of 11 instead of 10. See docs/regressions.md."]
fn level_100_gets_honey_on_roll_9() -> Result<()> {
    check(100, 9, SWEET_HONEY)
}
