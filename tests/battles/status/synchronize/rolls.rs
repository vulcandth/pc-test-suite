use super::*;
use crate::support::sides::both_sides;

// Use a roll that allows each contact ability to activate.
// This separates the substitute check from the chance of an effect.
fn protected(side: Side, attack: Move, condition: Status) -> Result<()> {
    let mut b = setup(side, SYNCHRONIZE, NO_ITEM, attack)?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    b.optional_roll_in(10, 2);
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.after.active(side).status, condition);
    assert!(t.after.active(side.other()).behind_substitute());
    assert_eq!(t.after.active(side.other()).status, condition);
    Ok(())
}

both_sides!(
    returns_burn_through_substitute_on_roll_2,
    protected(WILL_O_WISP, Burn)
);
both_sides!(
    returns_paralysis_through_substitute_on_roll_2,
    protected(GLARE, Paralysis)
);
both_sides!(
    returns_poison_through_substitute_on_roll_2,
    protected(POISONPOWDER, Poison),
    ignore_both =
        "Ordinary poison does not reach the attacker behind a substitute. See docs/regressions.md."
);
both_sides!(
    returns_toxic_through_substitute_on_roll_2,
    protected(TOXIC, Toxic)
);

// Synchronize must not depend on the random check for contact abilities.
// A game with no such check can leave the optional value unused.
fn returns(side: Side, attack: Move, condition: Status, ability: Ability, roll: u8) -> Result<()> {
    let mut b = setup(side, ability, NO_ITEM, attack)?;
    b.optional_roll_in(10, roll);
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.after.active(side).status, condition);
    let expected = if ability == SYNCHRONIZE {
        condition
    } else {
        Healthy
    };
    assert_eq!(t.after.active(side.other()).status, expected);
    Ok(())
}

both_sides!(
    returns_paralysis_on_roll_2,
    returns(GLARE, Paralysis, SYNCHRONIZE, 2)
);

both_sides!(
    returns_paralysis_on_roll_3,
    returns(GLARE, Paralysis, SYNCHRONIZE, 3),
    ignore_both =
        "Synchronize fails the random check for contact abilities. See docs/regressions.md."
);

both_sides!(
    does_not_return_paralysis_without_synchronize_on_roll_2,
    returns(GLARE, Paralysis, MAGIC_GUARD, 2)
);

both_sides!(
    returns_burn_on_roll_2,
    returns(WILL_O_WISP, Burn, SYNCHRONIZE, 2)
);

both_sides!(
    returns_burn_on_roll_3,
    returns(WILL_O_WISP, Burn, SYNCHRONIZE, 3),
    ignore_both =
        "Synchronize fails the random check for contact abilities. See docs/regressions.md."
);

both_sides!(
    does_not_return_burn_without_synchronize_on_roll_2,
    returns(WILL_O_WISP, Burn, MAGIC_GUARD, 2)
);

both_sides!(
    returns_poison_on_roll_2,
    returns(POISONPOWDER, Poison, SYNCHRONIZE, 2)
);

both_sides!(
    returns_poison_on_roll_3,
    returns(POISONPOWDER, Poison, SYNCHRONIZE, 3),
    ignore_both =
        "Synchronize fails the random check for contact abilities. See docs/regressions.md."
);

both_sides!(
    does_not_return_poison_without_synchronize_on_roll_2,
    returns(POISONPOWDER, Poison, MAGIC_GUARD, 2)
);

both_sides!(
    returns_toxic_on_roll_2,
    returns(TOXIC, Toxic, SYNCHRONIZE, 2)
);

both_sides!(
    returns_toxic_on_roll_3,
    returns(TOXIC, Toxic, SYNCHRONIZE, 3),
    ignore_both =
        "Synchronize fails the random check for contact abilities. See docs/regressions.md."
);

both_sides!(
    does_not_return_toxic_without_synchronize_on_roll_2,
    returns(TOXIC, Toxic, MAGIC_GUARD, 2)
);
