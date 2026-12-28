//! Test each held item with a level increase from 30 to 31.
//! The reference is https://www.polisheddex.app/guides/evolution-items.
use super::*;
use pc_test_suite::{Item, Species};

const PLAIN: u8 = 1;
const GALARIAN: u8 = 3;
const HISUIAN: u8 = 4;

fn level_up(
    species: Species,
    form: u8,
    item: Item,
    time: TimeOfDay,
    timing: Evolution,
) -> Result<Battle> {
    let holder = mon(species, [QUICK_ATTACK])
        .level(30)
        .xp_to_next(1)
        .form(form)
        .item(item);
    let mut b = trainer(holder, timing).time_of_day(time).start()?;
    knockout(&mut b)?;
    assert_eq!(
        b.player().level,
        31,
        "the first knockout must give one level"
    );
    Ok(b)
}

macro_rules! held_item {
    ($case:ident, $base:ident, $form:ident, $item:ident, $time:ident, $result:ident) => {
        mod $case {
            use super::*;

            fn first_ko(item: Item, timing: Evolution) -> Result<Battle> {
                level_up($base, $form, item, TimeOfDay::$time, timing)
            }

            #[test]
            fn evolves_during_battle() -> Result<()> {
                let b = first_ko(item::$item, DuringBattle)?;
                assert_eq!(b.player().species, $result);
                Ok(())
            }

            #[test]
            fn party_record_consumes_the_item_during_battle() -> Result<()> {
                let b = first_ko(item::$item, DuringBattle)?;
                let evolved = b.party(Player, 1)?;
                assert_eq!(evolved.species, $result, "the evolution must occur first");
                assert_eq!(evolved.item, item::NO_ITEM);
                Ok(())
            }

            #[test]
            #[ignore = "upstream #1784: the backup restores the item. Use cargo regressions"]
            fn item_stays_consumed_on_exit_after_mid_battle_evolution() -> Result<()> {
                let mut b = first_ko(item::$item, DuringBattle)?;
                assert_eq!(
                    b.player().species,
                    $result,
                    "the evolution must occur first"
                );
                knockout(&mut b)?;
                b.finish()?;
                assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
                Ok(())
            }

            #[test]
            fn stays_unevolved_without_the_item() -> Result<()> {
                let b = first_ko(item::NO_ITEM, DuringBattle)?;
                assert_eq!(b.player().species, $base);
                Ok(())
            }

            #[test]
            fn keeps_the_item_while_evolution_is_pending() -> Result<()> {
                let b = first_ko(item::$item, AfterBattle)?;
                assert_eq!(b.player().item, item::$item);
                Ok(())
            }

            #[test]
            fn evolves_after_battle() -> Result<()> {
                let mut b = first_ko(item::$item, AfterBattle)?;
                knockout(&mut b)?;
                b.finish()?;
                assert_eq!(b.party(Player, 1)?.species, $result);
                Ok(())
            }

            #[test]
            fn consumes_the_item_after_battle() -> Result<()> {
                let mut b = first_ko(item::$item, AfterBattle)?;
                knockout(&mut b)?;
                b.finish()?;
                let evolved = b.party(Player, 1)?;
                assert_eq!(evolved.species, $result, "the evolution must occur first");
                assert_eq!(evolved.item, item::NO_ITEM);
                Ok(())
            }
        }
    };
}

// Seadra and the Dragon Scale have separate tests in the parent module.
held_item!(poliwhirl, POLIWHIRL, PLAIN, KINGS_ROCK, Day, POLITOED);
held_item!(slowpoke, SLOWPOKE, PLAIN, KINGS_ROCK, Day, SLOWKING);
held_item!(
    galarian_slowpoke,
    SLOWPOKE,
    GALARIAN,
    KINGS_ROCK,
    Day,
    SLOWKING
);
held_item!(onix, ONIX, PLAIN, METAL_COAT, Day, STEELIX);
held_item!(koffing, KOFFING, PLAIN, CHARCOAL, Day, WEEZING);
held_item!(rhydon, RHYDON, PLAIN, PROTECTOR, Day, RHYPERIOR);
held_item!(scyther_metal_coat, SCYTHER, PLAIN, METAL_COAT, Day, SCIZOR);
held_item!(scyther_hard_stone, SCYTHER, PLAIN, HARD_STONE, Day, KLEAVOR);
held_item!(electabuzz, ELECTABUZZ, PLAIN, ELECTIRIZER, Day, ELECTIVIRE);
held_item!(magmar, MAGMAR, PLAIN, MAGMARIZER, Day, MAGMORTAR);
held_item!(porygon, PORYGON, PLAIN, UPGRADE, Day, PORYGON2);
held_item!(porygon2, PORYGON2, PLAIN, DUBIOUS_DISC, Day, PORYGON_Z);
held_item!(gligar, GLIGAR, PLAIN, RAZOR_FANG, Night, GLISCOR);
held_item!(sneasel, SNEASEL, PLAIN, RAZOR_CLAW, Night, WEAVILE);
held_item!(hisuian_sneasel, SNEASEL, HISUIAN, RAZOR_CLAW, Day, SNEASLER);
held_item!(happiny, HAPPINY, PLAIN, OVAL_STONE, Day, CHANSEY);

#[test]
fn galarian_slowpoke_keeps_its_region() -> Result<()> {
    let b = level_up(
        SLOWPOKE,
        GALARIAN,
        item::KINGS_ROCK,
        TimeOfDay::Day,
        DuringBattle,
    )?;
    assert_eq!(b.player().form, GALARIAN);
    Ok(())
}

#[test]
fn charcoal_selects_galarian_weezing() -> Result<()> {
    let b = level_up(KOFFING, PLAIN, item::CHARCOAL, TimeOfDay::Day, DuringBattle)?;
    assert_eq!(b.player().form, GALARIAN);
    Ok(())
}

#[test]
fn gligar_cannot_evolve_during_the_day() -> Result<()> {
    let b = level_up(
        GLIGAR,
        PLAIN,
        item::RAZOR_FANG,
        TimeOfDay::Day,
        DuringBattle,
    )?;
    assert_eq!(b.player().species, GLIGAR);
    Ok(())
}

#[test]
fn gligar_keeps_the_razor_fang_during_the_day() -> Result<()> {
    let mut b = level_up(GLIGAR, PLAIN, item::RAZOR_FANG, TimeOfDay::Day, AfterBattle)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::RAZOR_FANG);
    Ok(())
}

#[test]
fn johto_sneasel_cannot_evolve_during_the_day() -> Result<()> {
    let b = level_up(
        SNEASEL,
        PLAIN,
        item::RAZOR_CLAW,
        TimeOfDay::Day,
        DuringBattle,
    )?;
    assert_eq!(b.player().species, SNEASEL);
    Ok(())
}

#[test]
fn hisuian_sneasel_cannot_evolve_at_night() -> Result<()> {
    let b = level_up(
        SNEASEL,
        HISUIAN,
        item::RAZOR_CLAW,
        TimeOfDay::Night,
        DuringBattle,
    )?;
    assert_eq!(b.player().species, SNEASEL);
    Ok(())
}

#[test]
fn happiny_cannot_evolve_at_night() -> Result<()> {
    let b = level_up(
        HAPPINY,
        PLAIN,
        item::OVAL_STONE,
        TimeOfDay::Night,
        DuringBattle,
    )?;
    assert_eq!(b.player().species, HAPPINY);
    Ok(())
}

#[test]
fn a_held_linking_cord_does_not_evolve_kadabra() -> Result<()> {
    let b = level_up(
        KADABRA,
        PLAIN,
        item::LINKING_CORD,
        TimeOfDay::Day,
        DuringBattle,
    )?;
    assert_eq!(b.player().species, KADABRA);
    Ok(())
}
