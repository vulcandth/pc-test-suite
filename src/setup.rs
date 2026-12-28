//! Construct trainer parties before the game sends out either lead.
use crate::{Emulator, Mon, Team};
use anyhow::{Context, Result, ensure};
use vibe_emu_core::{
    debug::Register,
    gameboy::{Button, Buttons, Player},
};

pub(crate) fn initialize(emu: &mut Emulator, teams: &[Team; 2], seed: u32) -> Result<()> {
    // Boot the actual CGB init path, including double speed, interrupts, palettes,
    // DMA and the stack. Take over just before the title sequence.
    emu.run_to("CrystalIntroSequence", 600)?;
    emu.set("wOptions1", 0x0f)?; // instant text, A/B autoscroll, battle scene off
    emu.set("wOptions2", 0)?; // Set battle style
    emu.set("wInitialOptions", 0x83)?; // natures, abilities, physical/special split
    emu.set("wInitialOptions2", 0x06)?; // modern EVs, no XP or level-up prompts
    emu.set("wMonStatusFlags", 1)?; // no overworld trainer script
    emu.write("wPlayerID", &[0x12, 0x34])?;
    // "PC@" in this game's character map, including terminator.
    emu.write("wPlayerName", &[0x8f, 0x82, 0x53])?;
    emu.call("ClearBattleRAM")?;
    emu.set("wBattleMode", 2)?; // trainer battle
    emu.set("wBattleType", 0)?;
    emu.set("wOtherTrainerClass", 33)?; // Youngster
    emu.set("wOtherTrainerID", 1)?;
    emu.set("wTrainerClass", 33)?;
    emu.set("wCurOTMon", 0xff)?;
    emu.call("GetTrainerAttributes")?;

    for (team, prefix) in teams.iter().zip(["wParty", "wOTParty"]) {
        emu.set(&format!("{prefix}Count"), team.0.len() as u8)?;
        for (i, mon) in team.0.iter().enumerate() {
            let slot = format!("{prefix}Mon{}", i + 1);
            populate(emu, &slot, mon)
                .with_context(|| format!("setting up {slot} ({:?})", mon.species))?;
        }
    }
    emu.set("wCurPartyMon", 0)?;
    emu.call("LoadStandardFont")?;
    emu.call("LoadBattleFontsHPBar")?;
    emu.call("EmptyBattleTextbox")?;
    emu.call("LoadTileMapToTempTileMap")?;
    emu.set("hBGMapMode", 1)?;
    emu.gb
        .set_buttons(Player::One, Buttons::default().with(Button::A, true));
    emu.write("wRNGState", &seed.to_be_bytes())?;
    emu.begin("DoBattle")?;
    emu.run_to("BattleTurn", 1800)?;
    Ok(())
}

fn populate(emu: &mut Emulator, slot: &str, mon: &Mon) -> Result<()> {
    let species = mon.species.id() as u8;
    // PC keeps the ninth species bit in bit 5 of the second personality byte.
    let form = mon.form | if mon.species.id() > 255 { 0x20 } else { 0 };
    emu.set("wCurSpecies", species)?;
    emu.set("wCurPartySpecies", species)?;
    emu.set("wCurForm", form)?;
    emu.set("wCurPartyLevel", mon.level)?;
    emu.call("GetBaseData")?;

    let abilities = emu.read::<3>("wBaseAbility1")?;
    let ability = if let Some(requested) = mon.ability {
        abilities
            .iter()
            .position(|&id| id == requested.id())
            .with_context(|| {
                format!(
                    "{requested:?} is not available for {:?} form {}",
                    mon.species, mon.form
                )
            })?
    } else {
        0
    };
    let personality = ((ability as u8 + 1) << 5) | mon.nature.id();

    emu.set(&format!("{slot}Species"), species)?;
    emu.set(&format!("{slot}Item"), mon.item.id())?;
    emu.write(&format!("{slot}ID"), &emu.read::<2>("wPlayerID")?)?;
    emu.write(&format!("{slot}OT"), &emu.read::<8>("wPlayerName")?)?;
    emu.set(&format!("{slot}Level"), mon.level)?;
    emu.set(&format!("{slot}Happiness"), mon.happiness)?;
    emu.set(&format!("{slot}Status"), mon.status.encode()?)?;
    emu.write(
        &format!("{slot}Personality"),
        &[personality, form | (u8::from(mon.female) << 7)],
    )?;
    emu.write(&format!("{slot}EVs"), &mon.evs)?;
    let [h, a, d, s, c, f] = mon.dvs;
    emu.write(&format!("{slot}DVs"), &[h << 4 | a, d << 4 | s, c << 4 | f])?;

    let mut moves = [0; 4];
    let mut pp = [0; 4];
    let table = emu.rom.data("Moves", 255 * 8)?;
    for (i, &movement) in mon.moves.iter().enumerate() {
        let id = movement.id();
        let max_pp = table[(usize::from(id) - 1) * 8 + 5];
        let amount = mon
            .pp
            .iter()
            .find(|p| p.0 == movement)
            .map_or(max_pp, |p| p.1);
        ensure!(
            amount <= max_pp && max_pp > 0,
            "{movement:?} has {max_pp} base PP, got {amount}"
        );
        moves[i] = id;
        pp[i] = amount;
    }
    emu.write(&format!("{slot}Moves"), &moves)?;
    emu.write(&format!("{slot}PP"), &pp)?;

    // Use the ROM's routines for names, experience and stat calculation. This
    // includes the current form's base stats and the selected nature and EVs.
    emu.call("GetPartyPokemonName")?;
    emu.write(
        &format!("{slot}Nickname"),
        &emu.read::<11>("wStringBuffer1")?,
    )?;
    emu.register(Register::DE, u16::from(mon.level) << 8);
    emu.call("CalcExpAtLevel")?;
    emu.write(&format!("{slot}Exp"), &emu.read::<4>("hProduct")?[1..])?;

    let max = format!("{slot}MaxHP");
    emu.register(Register::BC, 0x0100); // apply EVs, no Hyper Training
    emu.register(
        Register::HL,
        emu.rom.symbol(&format!("{slot}EVs"))?.address - 1,
    );
    emu.register(Register::DE, emu.rom.symbol(&max)?.address);
    emu.call("CalcPkmnStats")?;
    let max_hp = emu.word(&max)?;
    let hp = mon.hp.unwrap_or(max_hp);
    ensure!(
        (1..=max_hp).contains(&hp),
        "starting HP {hp} outside 1..={max_hp}"
    );
    emu.write(&format!("{slot}HP"), &hp.to_be_bytes())?;
    Ok(())
}
