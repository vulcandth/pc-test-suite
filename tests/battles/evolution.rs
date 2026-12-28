//! Check evolution during battle and after the result.
//! See the evolution rules in docs/mechanics.md.
// Each timing gets a separate result and a separate failure report.
macro_rules! both_timings {
    ($name:ident, $check:ident($($arg:expr),* $(,)?)) => {
        mod $name {
            use super::*;

            #[test]
            fn during_battle() -> Result<()> {
                $check(DuringBattle, $($arg),*)
            }

            #[test]
            fn after_battle() -> Result<()> {
                $check(AfterBattle, $($arg),*)
            }
        }
    };
}

mod cancellation;
mod consumption;
mod critical_hits;
mod critical_trigger;
mod everstone;
mod friendship;
mod held;
mod locations;
mod messages;
mod move_requirement;
mod party;
mod tyrogue;

use Evolution::{AfterBattle, DuringBattle};
use pc_test_suite::prelude::*;

fn candidate(species: Species) -> Mon {
    mon(species, [QUICK_ATTACK]).level(30).xp_to_next(1)
}

// Give one level on the first knockout. Inspect the party at the selected time.
fn level_gain(builder: BattleBuilder, timing: Evolution) -> Result<Battle> {
    let mut b = builder.start()?;
    let level = b.player().level;
    knockout(&mut b)?;
    assert_eq!(
        b.party(Player, 1)?.level,
        level + 1,
        "the first knockout must give one level"
    );
    if timing == AfterBattle {
        knockout(&mut b)?;
        b.finish()?;
    }
    Ok(b)
}

fn check_species(b: &Battle, timing: Evolution, expected: Species) -> Result<()> {
    let party = b.party(Player, 1)?;
    assert_eq!(party.species, expected);
    if timing == DuringBattle {
        assert_eq!(
            b.player().species,
            expected,
            "the active member must agree with the party"
        );
    }
    Ok(())
}

fn onix() -> Mon {
    mon(ONIX, [QUICK_ATTACK])
        .level(30)
        .xp_to_next(1)
        .item(item::METAL_COAT)
}

fn bulbasaur() -> Mon {
    mon(BULBASAUR, [QUICK_ATTACK]).level(15).xp_to_next(1)
}

fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}

fn trainer(
    player: impl Into<pc_test_suite::Team>,
    timing: Evolution,
) -> pc_test_suite::BattleBuilder {
    Battle::builder(player, [target(), target()]).evolution(timing)
}

fn knockout(b: &mut Battle) -> Result<()> {
    // Hustle can cause a miss before the member earns any XP.
    if b.player().ability == ability::HUSTLE {
        b.accuracy_roll(Player, 0);
    }
    b.turn(QUICK_ATTACK, SPLASH)?;
    Ok(())
}

#[test]
fn knockout_awards_a_level_when_experience_is_on() -> Result<()> {
    let mut b = trainer(bulbasaur(), AfterBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().level, 16);
    Ok(())
}

#[test]
fn knockout_gives_no_experience_by_default() -> Result<()> {
    let mut b = Battle::new(bulbasaur(), [target(), target()])?;
    let start = b.experience(Player, 1)?;
    knockout(&mut b)?;
    assert_eq!(b.experience(Player, 1)?, start);
    Ok(())
}

#[test]
fn during_battle_evolves_before_the_next_turn() -> Result<()> {
    let mut b = trainer(bulbasaur(), DuringBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, IVYSAUR);
    Ok(())
}

#[test]
fn after_battle_keeps_the_original_species_for_the_next_turn() -> Result<()> {
    let mut b = trainer(bulbasaur(), AfterBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, BULBASAUR);
    Ok(())
}

#[test]
fn after_battle_evolves_on_exit() -> Result<()> {
    let mut b = trainer(bulbasaur(), AfterBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
fn during_battle_keeps_the_new_species_on_exit() -> Result<()> {
    let mut b = trainer(bulbasaur(), DuringBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
fn final_knockout_defers_evolution_even_with_during_battle() -> Result<()> {
    let mut b = Battle::builder(bulbasaur(), target())
        .evolution(DuringBattle)
        .start()?;
    knockout(&mut b)?;
    assert_eq!(b.party(Player, 1)?.species, BULBASAUR);
    Ok(())
}

#[test]
fn final_knockout_allows_evolution_on_exit() -> Result<()> {
    let mut b = Battle::builder(bulbasaur(), target())
        .evolution(DuringBattle)
        .start()?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
    Ok(())
}

#[test]
fn level_below_the_threshold_does_not_trigger_evolution() -> Result<()> {
    let mut b = trainer(bulbasaur().level(14), DuringBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, BULBASAUR);
    Ok(())
}

#[test]
fn everstone_blocks_evolution_during_battle() -> Result<()> {
    let mut b = trainer(bulbasaur().item(item::EVERSTONE), DuringBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, BULBASAUR);
    Ok(())
}

#[test]
fn everstone_blocks_evolution_after_battle() -> Result<()> {
    let mut b = trainer(bulbasaur().item(item::EVERSTONE), AfterBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, BULBASAUR);
    Ok(())
}

#[test]
fn everstone_stays_with_the_holder() -> Result<()> {
    let mut b = trainer(bulbasaur().item(item::EVERSTONE), DuringBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::EVERSTONE);
    Ok(())
}

fn seadra() -> Mon {
    mon(SEADRA, [QUICK_ATTACK]).level(40).xp_to_next(1)
}

#[test]
fn dragon_scale_evolves_seadra_during_battle() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), DuringBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, KINGDRA);
    Ok(())
}

#[test]
fn seadra_requires_a_dragon_scale() -> Result<()> {
    let mut b = trainer(seadra(), DuringBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, SEADRA);
    Ok(())
}

#[test]
fn dragon_scale_waits_for_the_end_with_after_battle() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), AfterBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, SEADRA);
    Ok(())
}

#[test]
fn dragon_scale_evolves_seadra_after_battle() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), AfterBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, KINGDRA);
    Ok(())
}

#[test]
fn after_battle_consumes_the_dragon_scale() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), AfterBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(
        b.party(Player, 1)?.species,
        KINGDRA,
        "Seadra must evolve first"
    );
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}

#[test]
#[ignore = "upstream #1784: active item remains after evolution. Use cargo regressions"]
fn during_battle_consumes_the_dragon_scale() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), DuringBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, KINGDRA, "Seadra must evolve first");
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
#[ignore = "upstream #1784: the backup restores the item. Use cargo regressions"]
fn during_battle_does_not_restore_the_dragon_scale_on_exit() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), DuringBattle).start()?;
    knockout(&mut b)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(
        b.party(Player, 1)?.species,
        KINGDRA,
        "Seadra must evolve first"
    );
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}
