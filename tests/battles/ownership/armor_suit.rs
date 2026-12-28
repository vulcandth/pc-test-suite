use super::*;
use item::{ARMOR_SUIT, METAL_COAT};

fn armored(movement: Move) -> Mon {
    mon(MEWTWO, [movement]).form(form::ARMORED).item(ARMOR_SUIT)
}

fn initial(side: Side, movement: Move, protected: bool) -> Result<()> {
    let user = mon(MEW, [movement]).level(30);
    let target = if protected {
        armored(SPLASH)
    } else {
        mon(SNORLAX, [SPLASH]).item(ARMOR_SUIT)
    };
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    if movement != TRICK {
        assert!(t.hits[0].damage() > 0);
    }
    if protected {
        pair(&b, side, NO_ITEM, ARMOR_SUIT)?;
        assert_eq!(b.party(side.other(), 1)?.form, form::ARMORED);
    } else {
        let taken = if movement == KNOCK_OFF {
            NO_ITEM
        } else {
            ARMOR_SUIT
        };
        pair(&b, side, taken, NO_ITEM)?;
    }
    Ok(())
}

fn outgoing(side: Side, protected: bool) -> Result<()> {
    let user = if protected {
        armored(TRICK)
    } else {
        mon(MEW, [TRICK]).item(ARMOR_SUIT)
    };
    let target = mon(EEVEE, [SPLASH]).item(METAL_COAT);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, TRICK, SPLASH)?;
    if protected {
        pair(&b, side, ARMOR_SUIT, METAL_COAT)
    } else {
        pair(&b, side, METAL_COAT, ARMOR_SUIT)
    }
}

fn receive(side: Side, species: Species, movement: Move) -> Result<()> {
    let user = mon(species, [movement]).level(30);
    let target = mon(MEW, [SPLASH]).item(ARMOR_SUIT);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    if movement != TRICK {
        assert!(t.hits[0].damage() > 0);
    }
    if species == MEWTWO {
        pair(&b, side, NO_ITEM, ARMOR_SUIT)
    } else {
        let taken = if movement == KNOCK_OFF {
            NO_ITEM
        } else {
            ARMOR_SUIT
        };
        pair(&b, side, taken, NO_ITEM)
    }
}

fn offer(side: Side, species: Species) -> Result<()> {
    let user = mon(MEW, [TRICK]).item(ARMOR_SUIT);
    let other = mon(species, [SPLASH]).item(METAL_COAT);
    let mut b = battle(side, user, other)?;
    play(&mut b, side, TRICK, SPLASH)?;
    if species == MEWTWO {
        pair(&b, side, ARMOR_SUIT, METAL_COAT)
    } else {
        pair(&b, side, METAL_COAT, ARMOR_SUIT)
    }
}

// A wild exchange changes the item record that the player takes out of battle.
fn exit(species: Species, expected: Item) -> Result<()> {
    let user = mon(species, [TRICK]).item(METAL_COAT);
    let other = mon(MEW, [SPLASH]).level(20).item(ARMOR_SUIT);
    let mut b = Battle::wild(user, other)?;
    let initial = b.party(Player, 1)?.form;
    b.turn(TRICK, SPLASH)?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.form, initial);
    assert_eq!(member.item, expected);
    Ok(())
}

both_sides!(
    knock_off_cannot_take_the_suit_from_armored_mewtwo,
    initial(KNOCK_OFF, true)
);
both_sides!(
    knock_off_can_remove_the_suit_from_snorlax,
    initial(KNOCK_OFF, false)
);

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn player_knock_off_cannot_remove_the_suit_for_plain_mewtwo() -> Result<()> {
    receive(Player, MEWTWO, KNOCK_OFF)
}

both_sides!(
    knock_off_can_remove_the_suit_for_alakazam,
    receive(ALAKAZAM, KNOCK_OFF)
);
both_sides!(
    thief_cannot_take_the_suit_from_armored_mewtwo,
    initial(THIEF, true)
);
both_sides!(
    thief_can_remove_the_suit_from_snorlax,
    initial(THIEF, false)
);

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn player_thief_cannot_remove_the_suit_for_plain_mewtwo() -> Result<()> {
    receive(Player, MEWTWO, THIEF)
}

both_sides!(
    thief_can_remove_the_suit_for_alakazam,
    receive(ALAKAZAM, THIEF)
);
both_sides!(
    trick_cannot_take_the_suit_from_armored_mewtwo,
    initial(TRICK, true)
);
both_sides!(
    trick_can_remove_the_suit_from_snorlax,
    initial(TRICK, false)
);

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn player_trick_cannot_remove_the_suit_for_plain_mewtwo() -> Result<()> {
    receive(Player, MEWTWO, TRICK)
}

both_sides!(
    trick_can_remove_the_suit_for_alakazam,
    receive(ALAKAZAM, TRICK)
);
both_sides!(armored_mewtwo_cannot_give_the_suit_away, outgoing(true));
both_sides!(mew_can_give_the_suit_away, outgoing(false));

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn player_mew_cannot_give_the_suit_to_plain_mewtwo() -> Result<()> {
    offer(Player, MEWTWO)
}

both_sides!(mew_can_give_the_suit_to_alakazam, offer(ALAKAZAM));

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn opponent_knock_off_cannot_remove_the_suit_for_plain_mewtwo() -> Result<()> {
    receive(Opponent, MEWTWO, KNOCK_OFF)
}

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn opponent_thief_cannot_remove_the_suit_for_plain_mewtwo() -> Result<()> {
    receive(Opponent, MEWTWO, THIEF)
}

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn opponent_trick_cannot_remove_the_suit_for_plain_mewtwo() -> Result<()> {
    receive(Opponent, MEWTWO, TRICK)
}

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn opponent_mew_cannot_give_the_suit_to_plain_mewtwo() -> Result<()> {
    offer(Opponent, MEWTWO)
}

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn plain_mewtwo_cannot_leave_a_wild_battle_with_the_suit() -> Result<()> {
    exit(MEWTWO, METAL_COAT)
}

#[test]
fn alakazam_can_leave_a_wild_battle_with_the_suit() -> Result<()> {
    exit(ALAKAZAM, ARMOR_SUIT)
}

// This encounter starts with an ordinary wild Pokémon that has no held item.
fn relay(species: Species, expected: Item) -> Result<()> {
    let lead = mon(ALAKAZAM, [TRICK]).item(ARMOR_SUIT);
    let recipient = mon(species, [TRICK]);
    let mut b = Battle::builder([lead, recipient], mon(MAGIKARP, [SPLASH]).level(5))
        .wild()
        .start()?;
    let initial = b.party(Player, 2)?.form;
    b.turn(TRICK, SPLASH)?;
    held(&b, Player, NO_ITEM)?;
    assert_eq!(b.opponent().item, ARMOR_SUIT);
    b.turn(switch(2), SPLASH)?;
    b.turn(TRICK, SPLASH)?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    let member = b.party(Player, 2)?;
    assert_eq!(member.form, initial);
    assert_eq!(member.item, expected);
    Ok(())
}

#[test]
#[ignore = "The game checks only the armored form of Mewtwo. See docs/regressions.md."]
fn plain_mewtwo_cannot_take_the_suit_via_wild_magikarp() -> Result<()> {
    relay(MEWTWO, NO_ITEM)
}

#[test]
fn kadabra_can_take_the_suit_via_wild_magikarp() -> Result<()> {
    relay(KADABRA, ARMOR_SUIT)
}
