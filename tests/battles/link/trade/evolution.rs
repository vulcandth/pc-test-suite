//! A trade can evolve the received member. An evolution item must be gone after the save.
use super::*;
use item::*;

fn check(sender: Mon, species: Species, form: u8, item: Item) -> Result<()> {
    let mut game = LinkTrade::new(mon(EEVEE, [TACKLE]), sender)?;
    game.trade(1, 1)?.assert_synced();
    let received = game.party(Player, Player, 1)?;
    assert_eq!((received.species, received.form), (species, form));
    assert_eq!(received.item, item);
    assert_eq!(game.saved(Player, 1)?, received);
    Ok(())
}

macro_rules! direct {
    ($name:ident, $from:ident, $to:ident, $form:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn evolves_without_a_linking_cord() -> Result<()> {
                check(mon($from, [SPLASH]).form($form), $to, $form, NO_ITEM)
            }

            #[test]
            fn everstone_prevents_evolution() -> Result<()> {
                check(
                    mon($from, [SPLASH]).form($form).item(EVERSTONE),
                    $from,
                    $form,
                    EVERSTONE,
                )
            }
        }
    };
}

direct!(kadabra, KADABRA, ALAKAZAM, form::PLAIN);
direct!(machoke, MACHOKE, MACHAMP, form::PLAIN);
direct!(graveler, GRAVELER, GOLEM, form::PLAIN);
direct!(alolan_graveler, GRAVELER, GOLEM, form::ALOLAN);
direct!(haunter, HAUNTER, GENGAR, form::PLAIN);

macro_rules! held {
    ($name:ident, $from:ident, $to:ident, $item:ident) => {
        held!($name, $from, form::PLAIN, $to, form::PLAIN, $item);
    };
    ($name:ident, $from:ident, $before:expr, $to:ident, $after:expr, $item:ident) => {
        mod $name {
            use super::*;

            #[test]
            fn evolution_consumes_the_item() -> Result<()> {
                check(
                    mon($from, [SPLASH]).form($before).item($item),
                    $to,
                    $after,
                    NO_ITEM,
                )
            }

            #[test]
            fn no_evolution_without_the_item() -> Result<()> {
                check(mon($from, [SPLASH]).form($before), $from, $before, NO_ITEM)
            }
        }
    };
}

held!(poliwhirl, POLIWHIRL, POLITOED, KINGS_ROCK);
held!(slowpoke, SLOWPOKE, SLOWKING, KINGS_ROCK);
held!(
    galarian_slowpoke,
    SLOWPOKE,
    form::GALARIAN,
    SLOWKING,
    form::GALARIAN,
    KINGS_ROCK
);
held!(onix, ONIX, STEELIX, METAL_COAT);
held!(
    koffing,
    KOFFING,
    form::PLAIN,
    WEEZING,
    form::GALARIAN,
    CHARCOAL
);
held!(rhydon, RHYDON, RHYPERIOR, PROTECTOR);
held!(seadra, SEADRA, KINGDRA, DRAGON_SCALE);
held!(scyther, SCYTHER, SCIZOR, METAL_COAT);
held!(electabuzz, ELECTABUZZ, ELECTIVIRE, ELECTIRIZER);
held!(magmar, MAGMAR, MAGMORTAR, MAGMARIZER);
held!(porygon, PORYGON, PORYGON2, UPGRADE);
held!(porygon2, PORYGON2, PORYGON_Z, DUBIOUS_DISC);

#[test]
fn a_direct_evolution_keeps_an_unrelated_item() -> Result<()> {
    check(
        mon(HAUNTER, [LICK]).item(LEFTOVERS),
        GENGAR,
        form::PLAIN,
        LEFTOVERS,
    )
}

#[test]
fn the_wrong_item_stays_with_the_original_species() -> Result<()> {
    check(
        mon(ONIX, [TACKLE]).item(DRAGON_SCALE),
        ONIX,
        form::PLAIN,
        DRAGON_SCALE,
    )
}

#[test]
fn a_metal_coat_on_the_other_offer_cannot_evolve_onix() -> Result<()> {
    let mut game = LinkTrade::new(mon(ONIX, [TACKLE]), mon(EEVEE, [TACKLE]).item(METAL_COAT))?;
    game.trade(1, 1)?;
    assert_eq!(game.party(Opponent, Player, 1)?.species, ONIX);
    assert_eq!(game.party(Player, Player, 1)?.item, METAL_COAT);
    Ok(())
}

#[test]
fn both_recipients_can_evolve_before_the_next_exchange() -> Result<()> {
    let mut game = LinkTrade::new(mon(HAUNTER, [LICK]), mon(ONIX, [TACKLE]).item(METAL_COAT))?;
    game.trade(1, 1)?.assert_synced();
    let a = game.party(Player, Player, 1)?;
    let b = game.party(Opponent, Player, 1)?;
    assert_eq!((a.species, a.item), (STEELIX, NO_ITEM));
    assert_eq!(b.species, GENGAR);
    synced(&game)
}

#[test]
fn a_canceled_trade_keeps_both_species_and_the_evolution_item() -> Result<()> {
    let mut game = LinkTrade::new(mon(HAUNTER, [LICK]), mon(ONIX, [TACKLE]).item(METAL_COAT))?;
    game.offer(1, 1, Accept, Cancel)?;
    assert_eq!(game.party(Player, Player, 1)?.species, HAUNTER);
    let onix = game.party(Opponent, Player, 1)?;
    assert_eq!((onix.species, onix.item), (ONIX, METAL_COAT));
    Ok(())
}
