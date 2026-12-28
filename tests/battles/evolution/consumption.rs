//! Regression tests for https://github.com/Rangi42/polishedcrystal/issues/1784.
//! Check the active member, the party record, and the item backup separately.
use super::*;

fn onix() -> Mon {
    mon(ONIX, [QUICK_ATTACK])
        .level(30)
        .xp_to_next(1)
        .item(item::METAL_COAT)
}

fn steelix(timing: Evolution) -> Result<Battle> {
    let mut b = trainer(onix(), timing).start()?;
    knockout(&mut b)?;
    if timing == DuringBattle {
        assert_eq!(
            b.player().species,
            STEELIX,
            "Onix must evolve before the next turn"
        );
    }
    Ok(b)
}

#[test]
fn party_record_loses_the_dragon_scale_during_battle() -> Result<()> {
    let mut b = trainer(seadra().item(item::DRAGON_SCALE), DuringBattle).start()?;
    knockout(&mut b)?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.species, KINGDRA, "Seadra must evolve first");
    assert_eq!(member.item, item::NO_ITEM);
    Ok(())
}

#[test]
#[ignore = "upstream #1784: active Steelix retains its Metal Coat. Use cargo regressions"]
fn active_steelix_loses_the_metal_coat_during_battle() -> Result<()> {
    let b = steelix(DuringBattle)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
#[ignore = "upstream #1784: item backup is stale. Use cargo regressions"]
fn evolution_clears_the_matching_item_backup() -> Result<()> {
    let b = steelix(DuringBattle)?;
    assert_eq!(b.emulator().byte("wPartyBackupItems")?, item::NO_ITEM.id());
    Ok(())
}

#[test]
fn backup_keeps_the_metal_coat_before_deferred_evolution() -> Result<()> {
    let b = steelix(AfterBattle)?;
    assert_eq!(
        b.emulator().byte("wPartyBackupItems")?,
        item::METAL_COAT.id()
    );
    Ok(())
}

#[test]
fn final_knockout_consumes_the_metal_coat_on_exit() -> Result<()> {
    let mut b = Battle::builder(onix(), target())
        .evolution(DuringBattle)
        .start()?;
    knockout(&mut b)?;
    b.finish()?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.species, STEELIX, "Onix must evolve first");
    assert_eq!(member.item, item::NO_ITEM);
    Ok(())
}

#[test]
#[ignore = "upstream #1784: post-battle evolution leaves the backup intact. Use cargo regressions"]
fn after_battle_clears_the_matching_item_backup() -> Result<()> {
    let mut b = steelix(AfterBattle)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, STEELIX);
    assert_eq!(b.emulator().byte("wPartyBackupItems")?, item::NO_ITEM.id());
    Ok(())
}

#[test]
#[ignore = "upstream #1784: post-battle evolution leaves the active item intact. Use cargo regressions"]
fn after_battle_clears_the_active_item_record() -> Result<()> {
    let mut b = steelix(AfterBattle)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, STEELIX);
    assert_eq!(b.emulator().byte("wBattleMonItem")?, item::NO_ITEM.id());
    Ok(())
}

#[test]
fn normal_level_evolution_keeps_an_unrelated_item() -> Result<()> {
    let mut b = trainer(bulbasaur().item(item::LEFTOVERS), DuringBattle).start()?;
    knockout(&mut b)?;
    assert_eq!(b.player().species, IVYSAUR);
    assert_eq!(b.player().item, item::LEFTOVERS);
    Ok(())
}

fn bench_evolution() -> Result<Battle> {
    let lead = mon(EEVEE, [QUICK_ATTACK]).item(item::METAL_COAT);
    let mut b = trainer([onix(), lead], DuringBattle).start()?;
    b.turn(switch(2), SPLASH)?;
    knockout(&mut b)?;
    assert_eq!(
        b.party(Player, 1)?.species,
        STEELIX,
        "the former lead must evolve on the bench"
    );
    Ok(b)
}

#[test]
fn bench_evolution_does_not_remove_the_active_members_matching_item() -> Result<()> {
    let b = bench_evolution()?;
    assert_eq!(b.player().item, item::METAL_COAT);
    Ok(())
}

#[test]
fn bench_evolution_does_not_replace_the_active_member() -> Result<()> {
    let b = bench_evolution()?;
    assert_eq!(b.player().species, EEVEE);
    Ok(())
}

#[test]
#[ignore = "upstream #1784: the backup restores the item on the bench. Use cargo regressions"]
fn bench_evolution_consumes_only_the_item_in_the_original_slot() -> Result<()> {
    let mut b = bench_evolution()?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::NO_ITEM);
    Ok(())
}

fn trick_evolution() -> Result<Battle> {
    let lead = mon(ONIX, [TRICK, QUICK_ATTACK])
        .level(30)
        .xp_to_next(1)
        .item(item::LEFTOVERS);
    let team = [target().item(item::METAL_COAT), target()];
    let mut b = Battle::builder(lead, team)
        .evolution(DuringBattle)
        .start()?;
    b.turn(TRICK, SPLASH)?;
    assert_eq!(
        b.player().item,
        item::METAL_COAT,
        "Trick must transfer the Metal Coat"
    );
    knockout(&mut b)?;
    assert_eq!(b.player().species, STEELIX);
    Ok(b)
}

#[test]
fn trick_preserves_a_different_item_in_the_backup() -> Result<()> {
    let mut b = trick_evolution()?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, item::LEFTOVERS);
    Ok(())
}

#[test]
#[ignore = "upstream #1784: active Steelix retains the item from Trick. Use cargo regressions"]
fn evolution_consumes_the_active_item_from_trick() -> Result<()> {
    let b = trick_evolution()?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn after_battle_preserves_a_different_active_item_from_trick() -> Result<()> {
    let lead = mon(ONIX, [TRICK, QUICK_ATTACK])
        .level(30)
        .xp_to_next(1)
        .item(item::METAL_COAT);
    let mut b = Battle::builder(lead, target().item(item::LEFTOVERS))
        .evolution(AfterBattle)
        .start()?;
    b.turn(TRICK, SPLASH)?;
    knockout(&mut b)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.species, STEELIX);
    assert_eq!(b.emulator().byte("wBattleMonItem")?, item::LEFTOVERS.id());
    Ok(())
}
