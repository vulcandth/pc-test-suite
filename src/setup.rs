//! Make the two teams before the first member of each team enters the battle.
use crate::{Emulator, Mon, Team, TimeOfDay};
use anyhow::{Context, Result, ensure};
use vibe_emu_core::{
    debug::Register,
    gameboy::{Button, Buttons, Player},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Encounter {
    Trainer(crate::Trainer),
    Wild(WildLocation),
}

/// Select the conditions of a wild encounter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WildLocation {
    Land,
    Cave,
    Fishing,
    Surf,
}

pub(crate) struct Settings<'a> {
    pub seed: u32,
    pub rules: crate::rules::Rules,
    pub time: TimeOfDay,
    pub style: crate::BattleStyle,
    pub encounter: Encounter,
    pub bag: &'a [(crate::Item, u8)],
    pub caught_before: bool,
}

pub(crate) fn initialize(
    emu: &mut Emulator,
    teams: &[Team; 2],
    settings: Settings<'_>,
    trace: &mut crate::artifacts::Trace,
) -> Result<()> {
    let Settings {
        seed,
        rules,
        time,
        style,
        encounter,
        bag,
        caught_before,
    } = settings;
    // The game initializes the hardware and the stack before the title sequence.
    emu.run_to("CrystalIntroSequence", 600)?;
    emu.set("wOptions1", 0x0f)?; // instant text, A/B autoscroll, battle scene off
    let tower = rules.format == crate::BattleFormat::Tower;
    // RunBattleTowerTrainer selects Set before the battle.
    emu.set("wOptions2", if tower { 0 } else { style as u8 })?;
    emu.set("wOptions3", 4)?; // no nickname prompt after a capture
    let [first, second] = rules.options();
    emu.set("wInitialOptions", first)?;
    emu.set("wInitialOptions2", second)?;
    emu.set("wTimeOfDay", time as u8)?;
    emu.set("wMonStatusFlags", 1)?; // no overworld trainer script
    emu.write("wPlayerID", &[0x12, 0x34])?;
    // The character map uses @ as the terminator for the name PC.
    emu.write("wPlayerName", &[0x8f, 0x82, 0x53])?;
    emu.call("ClearBattleRAM")?;
    crate::bag::prepare(emu, bag)?;
    emu.set("wInBattleTowerBattle", u8::from(tower))?;
    // BATTLETYPE_INVERSE in constants/battle_constants.asm.
    emu.set(
        "wBattleType",
        if rules.format == crate::BattleFormat::Inverse {
            10
        } else {
            0
        },
    )?;
    if let Encounter::Trainer(class) = encounter {
        emu.set("wBattleScriptFlags", 0x81)?; // Script_loadtrainer
        emu.set("wBattleMode", 2)?;
        emu.set("wOtherTrainerClass", class.id())?;
        emu.set("wOtherTrainerID", 1)?;
        emu.set("wTrainerClass", class.id())?;
        emu.set("wCurOTMon", 0xff)?;
        emu.call("GetTrainerAttributes")?;
    }

    for (team, prefix) in teams.iter().zip(["wParty", "wOTParty"]) {
        emu.set(&format!("{prefix}Count"), team.0.len() as u8)?;
        for (i, mon) in team.0.iter().enumerate() {
            let slot = format!("{prefix}Mon{}", i + 1);
            populate(emu, &slot, mon)
                .with_context(|| format!("setting up {slot} ({:?})", mon.species))?;
        }
    }
    if matches!(encounter, Encounter::Trainer(_)) {
        // The usual trainer loader uses the level of the last opponent for the prize.
        let last = teams[1].0.last().context("trainer has no party")?;
        emu.set("wCurPartyLevel", last.level)?;
        emu.call("ComputeTrainerReward")?;
    }
    emu.set("wCurPartyMon", 0)?;
    emu.call("LoadStandardFont")?;
    emu.call("LoadBattleFontsHPBar")?;
    emu.call("EmptyBattleTextbox")?;
    emu.call("LoadTileMapToTempTileMap")?;
    emu.set("hBGMapMode", 1)?;
    emu.gb
        .set_buttons(Player::One, Buttons::default().with(Button::A, true));
    if let Some(map) = rules.map {
        let [group, number] = map.id().to_be_bytes();
        emu.set("wMapGroup", group)?;
        emu.set("wMapNumber", number)?;
        let environment = emu.call("GetMapEnvironment")?.a;
        emu.set("wEnvironment", environment)?;
        if let Some(intensity) = rules.forecast {
            emu.write("wOvercastRandomMaps", &[intensity as u8, group, number])?;
        }
    }
    // Keep the daily weather table stable. The game still checks map and weekday rules.
    emu.set("wCurDay", rules.day as u8)?;
    emu.set("wOvercastRandomDay", rules.day as u8)?;
    if let Encounter::Wild(location) = encounter {
        // The route and cave values come from constants/map_data_constants.asm.
        if rules.map.is_none() {
            emu.set(
                "wEnvironment",
                if location == WildLocation::Cave { 5 } else { 1 },
            )?;
        }
        match location {
            WildLocation::Land => (),
            WildLocation::Cave => ensure!(
                emu.byte("wEnvironment")? == 5,
                "the selected map is not a cave"
            ),
            WildLocation::Fishing => emu.set("wBattleType", 3)?,
            WildLocation::Surf => emu.set("wPlayerState", 4)?,
        }
        if caught_before {
            let species = emu.byte("wOTPartyMon1Species")?;
            let form = emu.byte("wOTPartyMon1Form")? & 0x3f;
            emu.register(Register::BC, u16::from_be_bytes([form, species]));
            emu.call("SetSeenAndCaughtMon")?;
        }
        wild_opponent(emu)?;
        emu.call("LoadTileMapToTempTileMap")?;
    }
    emu.write("wRNGState", &seed.to_be_bytes())?;
    emu.begin("DoBattle")?;
    let turn = emu.breakpoint("BattleTurn")?;
    let crash = emu.breakpoint("Crash")?;
    let deadline = emu.gb.elapsed_dots() + 1800 * crate::emulator::FRAME;
    let hit = crate::messages::until(emu, &[turn, crash], deadline, trace)?;
    ensure!(
        hit == turn,
        "game crash before turn 1 at {}",
        emu.location()
    );
    Ok(())
}

/// The game uses the specified party member in place of a random encounter.
/// InitEnemy sets the mode and loads the active record, stats, and display.
fn wild_opponent(emu: &mut Emulator) -> Result<()> {
    use crate::emulator::{FRAME, RETURN};
    let loader = emu.breakpoint("LoadEnemyWildmon")?;
    let crash = emu.breakpoint("Crash")?;
    let deadline = emu.gb.elapsed_dots() + 600 * FRAME;
    emu.set("wOtherTrainerClass", 0)?;
    emu.set("wTrainerClass", 0)?;
    emu.begin("InitEnemy")?;
    ensure!(
        emu.until(&[loader, crash, RETURN], deadline)? == loader,
        "game skipped the wild encounter"
    );
    emu.set("wCurOTMon", 0)?;
    emu.set("wMonType", 1)?;
    let species = emu.byte("wOTPartyMon1Species")?;
    emu.set("wTempEnemyMonSpecies", species)?;
    emu.set("wEnemyMonSpecies", species)?;
    emu.set("wEnemyMonCatchRate", emu.byte("wBaseCatchRate")?)?;
    emu.ret(0, 0x80)?;
    ensure!(
        emu.until(&[RETURN, crash], deadline)? == RETURN,
        "game crash during the wild encounter"
    );
    Ok(())
}

fn experience_at(emu: &mut Emulator, level: u8) -> Result<u32> {
    emu.register(Register::DE, u16::from(level) << 8);
    emu.call("CalcExpAtLevel")?;
    let [_, hi, mid, lo] = emu.read("hProduct")?;
    Ok(u32::from_be_bytes([0, hi, mid, lo]))
}

fn populate(emu: &mut Emulator, slot: &str, mon: &Mon) -> Result<()> {
    let species = mon.species.id() as u8;
    // The game puts the ninth species bit in bit 5 of the second personality byte.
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

    // Use the game routines for names, experience, and stats.
    // The game uses the form, nature, and effort values for the calculation.
    emu.call("GetPartyPokemonName")?;
    emu.write(
        &format!("{slot}Nickname"),
        &emu.read::<11>("wStringBuffer1")?,
    )?;
    let minimum = experience_at(emu, mon.level)?;
    let experience = if let Some(points) = mon.xp_to_next {
        let next = experience_at(emu, mon.level + 1)?;
        next.checked_sub(points)
            .filter(|&xp| xp >= minimum)
            .with_context(|| format!("{points} XP to next level is outside level {}", mon.level))?
    } else {
        minimum
    };
    emu.write(&format!("{slot}Exp"), &experience.to_be_bytes()[1..])?;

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
    ensure!(hp <= max_hp, "starting HP {hp} exceeds {max_hp}");
    emu.write(&format!("{slot}HP"), &hp.to_be_bytes())?;
    Ok(())
}
