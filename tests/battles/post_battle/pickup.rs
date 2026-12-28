use super::*;
use item::{
    ANTIDOTE, BIG_NUGGET, BOTTLE_CAP, DESTINY_KNOT, DUSK_STONE, ELIXIR, ESCAPE_ROPE, ETHER,
    FULL_HEAL, FULL_RESTORE, GREAT_BALL, HYPER_POTION, KINGS_ROCK, LEFTOVERS, LUCKY_EGG,
    MAX_ELIXIR, MAX_ETHER, MAX_REVIVE, NUGGET, POTION, PP_UP, RARE_CANDY, REPEL, REVIVE,
    SHINY_STONE, SUPER_POTION, ULTRA_BALL,
};

fn reward(level: u8, roll: u8, rare: Option<u8>, expected: Item) -> Result<()> {
    let mut b = victory([lead(), collector(PICKUP, level)])?;
    b.roll_in(10, 0).pickup_roll(roll);
    if let Some(value) = rare {
        b.rare_pickup_byte(value);
    }
    b.finish()?;
    assert_eq!(
        b.reward_checks(),
        [RewardCheck {
            slot: 2,
            ability: PICKUP,
            limit: 10,
            roll: 0,
            pickup_roll: Some(roll),
            rare_byte: rare,
            offered: Some(expected),
        }]
    );
    let holder = b.party(Player, 2)?;
    assert_eq!(holder.level, level);
    assert_eq!(holder.item, expected);
    Ok(())
}

// The first and last columns move one position at each level boundary.
// The two rare rewards change at the same level.
macro_rules! band {
    ($name:ident,$low:literal,$high:literal,$first:ident,$last:ident,$rare_a:ident,$rare_b:ident) => {
        mod $name {
            use super::*;
            #[test]
            fn first_common_reward_at_the_lower_level() -> Result<()> {
                reward($low, 70, None, $first)
            }
            #[test]
            fn first_common_reward_at_the_upper_level() -> Result<()> {
                reward($high, 99, None, $first)
            }
            #[test]
            fn last_common_reward_at_the_lower_level() -> Result<()> {
                reward($low, 2, None, $last)
            }
            #[test]
            fn last_common_reward_at_the_upper_level() -> Result<()> {
                reward($high, 5, None, $last)
            }
            #[test]
            fn rare_roll_zero_and_byte_127() -> Result<()> {
                reward($low, 0, Some(127), $rare_a)
            }
            #[test]
            fn rare_roll_zero_and_byte_128() -> Result<()> {
                reward($low, 0, Some(128), $rare_b)
            }
            #[test]
            fn rare_roll_one_and_byte_zero() -> Result<()> {
                reward($high, 1, Some(0), $rare_a)
            }
            #[test]
            fn rare_roll_one_and_byte_255() -> Result<()> {
                reward($high, 1, Some(255), $rare_b)
            }
        }
    };
}

band!(
    levels_01_to_10,
    1,
    10,
    POTION,
    ULTRA_BALL,
    HYPER_POTION,
    NUGGET
);
band!(
    levels_11_to_20,
    11,
    20,
    ANTIDOTE,
    REVIVE,
    NUGGET,
    KINGS_ROCK
);
band!(
    levels_21_to_30,
    21,
    30,
    SUPER_POTION,
    RARE_CANDY,
    KINGS_ROCK,
    FULL_RESTORE
);
band!(
    levels_31_to_40,
    31,
    40,
    GREAT_BALL,
    DUSK_STONE,
    FULL_RESTORE,
    ETHER
);
band!(
    levels_41_to_50,
    41,
    50,
    REPEL,
    SHINY_STONE,
    ETHER,
    LUCKY_EGG
);
band!(
    levels_51_to_60,
    51,
    60,
    ESCAPE_ROPE,
    MAX_ETHER,
    LUCKY_EGG,
    DESTINY_KNOT
);
band!(
    levels_61_to_70,
    61,
    70,
    FULL_HEAL,
    FULL_RESTORE,
    DESTINY_KNOT,
    ELIXIR
);
band!(
    levels_71_to_80,
    71,
    80,
    HYPER_POTION,
    MAX_REVIVE,
    ELIXIR,
    BIG_NUGGET
);
band!(
    levels_81_to_90,
    81,
    90,
    ULTRA_BALL,
    PP_UP,
    BIG_NUGGET,
    LEFTOVERS
);
band!(
    levels_91_to_100,
    91,
    100,
    REVIVE,
    MAX_ELIXIR,
    LEFTOVERS,
    BOTTLE_CAP
);

// Test adjacent results at each common probability limit in one level band.
macro_rules! boundary {
    ($name:ident,$at:literal,$before:ident,$after:ident) => {
        mod $name {
            use super::*;
            #[test]
            fn one_below_the_limit() -> Result<()> {
                reward(50, $at - 1, None, $before)
            }
            #[test]
            fn at_the_limit() -> Result<()> {
                reward(50, $at, None, $after)
            }
        }
    };
}

boundary!(roll_06, 6, SHINY_STONE, DUSK_STONE);
boundary!(roll_10, 10, DUSK_STONE, RARE_CANDY);
boundary!(roll_20, 20, RARE_CANDY, REVIVE);
boundary!(roll_30, 30, REVIVE, ULTRA_BALL);
boundary!(roll_40, 40, ULTRA_BALL, HYPER_POTION);
boundary!(roll_50, 50, HYPER_POTION, FULL_HEAL);
boundary!(roll_60, 60, FULL_HEAL, ESCAPE_ROPE);
boundary!(roll_70, 70, ESCAPE_ROPE, REPEL);

#[test]
fn roll_one_uses_the_rare_table() -> Result<()> {
    reward(50, 1, Some(127), ETHER)
}

#[test]
fn roll_two_uses_the_common_table() -> Result<()> {
    reward(50, 2, None, SHINY_STONE)
}
