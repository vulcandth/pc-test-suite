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
    Special(WildKind),
    Contest(u8),
    Safari(u8),
}

impl Encounter {
    pub(crate) fn is_wild(self) -> bool {
        !matches!(self, Self::Trainer(_))
    }

    // The values correspond to wBattleType in constants/battle_constants.asm.
    pub(crate) fn battle_type(self) -> u8 {
        match self {
            Self::Trainer(_) => 0,
            Self::Wild(WildLocation::Fishing) => 3,
            Self::Wild(_) => 0,
            Self::Special(kind) => kind as u8,
            Self::Contest(_) => 6,
            Self::Safari(_) => 7,
        }
    }
}

/// Select a wild battle type that has special rules for attacks, capture, or escape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WildKind {
    Roaming = 5,
    Ghost = 8,
    Trap = 11,
    Legendary = 14,
}

/// Select the conditions of a wild encounter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WildLocation {
    Land,
    Cave,
    Fishing,
    Surf,
}

pub(crate) mod cache;
pub(crate) use cache::start;

// This value includes all inputs up to the first decision in the battle.
#[derive(PartialEq, Eq)]
pub(crate) struct Settings {
    pub teams: [Team; 2],
    pub seed: u32,
    pub rules: crate::rules::Rules,
    pub time: TimeOfDay,
    pub style: crate::BattleStyle,
    pub encounter: Encounter,
    pub bag: Vec<(crate::Item, u8)>,
    pub collection: crate::capture::Collection,
    pub entry: Option<Mon>,
    pub opening: [std::collections::VecDeque<u8>; 2],
}

pub(crate) fn boot(
    emu: &mut Emulator,
    rules: crate::rules::Rules,
    style: crate::BattleStyle,
    time: TimeOfDay,
) -> Result<()> {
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
    Ok(())
}

pub(crate) fn populate_team(emu: &mut Emulator, prefix: &str, team: &Team) -> Result<()> {
    emu.set(&format!("{prefix}Count"), team.0.len() as u8)?;
    for (i, mon) in team.0.iter().enumerate() {
        let slot = format!("{prefix}Mon{}", i + 1);
        populate(emu, &slot, mon)
            .with_context(|| format!("setting up {slot} ({:?})", mon.species))?;
    }
    Ok(())
}

pub(crate) fn advance_text(emu: &mut Emulator) -> Result<()> {
    emu.set("hBGMapMode", 1)?;
    emu.gb
        .set_buttons(Player::One, Buttons::default().with(Button::A, true));
    Ok(())
}

fn initialize(
    emu: &mut Emulator,
    settings: &Settings,
    trace: &mut crate::artifacts::Trace,
) -> Result<()> {
    let Settings {
        ref teams,
        seed,
        rules,
        time,
        style,
        encounter,
        ref bag,
        ref collection,
        ref entry,
        ref opening,
    } = *settings;
    boot(emu, rules, style, time)?;
    let tower = rules.format == crate::BattleFormat::Tower;
    emu.write("wPlayerID", &[0x12, 0x34])?;
    // The character map uses @ as the terminator for the name PC.
    emu.write("wPlayerName", &[0x8f, 0x82, 0x53])?;
    if encounter.is_wild() {
        // A blank cartridge has no free box slots until the game creates them.
        emu.set("wCurBox", 0)?;
        emu.call("InitializeBoxes")?;
    }
    emu.call("ClearBattleRAM")?;
    crate::bag::prepare(emu, bag)?;
    emu.set("wInBattleTowerBattle", u8::from(tower))?;
    // BATTLETYPE_INVERSE in constants/battle_constants.asm.
    emu.set(
        "wBattleType",
        if rules.format == crate::BattleFormat::Inverse {
            10
        } else {
            encounter.battle_type()
        },
    )?;
    match encounter {
        Encounter::Contest(balls) => {
            emu.set("wParkBallsRemaining", balls)?;
            if let Some(member) = entry {
                populate(emu, "wContestMon", member)?;
                crate::capture::register(emu, member.species, member.form)?;
            } else {
                emu.set("wContestMonSpecies", 0)?;
            }
        }
        Encounter::Safari(balls) => emu.set("wSafariBallsRemaining", balls)?,
        _ => {}
    }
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
        populate_team(emu, prefix, team)?;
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
    advance_text(emu)?;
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
    collection.prepare(emu)?;
    if encounter.is_wild() {
        let location = if let Encounter::Wild(location) = encounter {
            location
        } else {
            WildLocation::Land
        };
        // The route and cave values come from constants/map_data_constants.asm.
        if rules.map.is_none() {
            emu.set(
                "wEnvironment",
                if location == WildLocation::Cave { 5 } else { 1 },
            )?;
        }
        match location {
            WildLocation::Land | WildLocation::Fishing => (),
            WildLocation::Cave => ensure!(
                emu.byte("wEnvironment")? == 5,
                "the selected map is not a cave"
            ),
            WildLocation::Surf => emu.set("wPlayerState", 4)?,
        }
        if encounter == Encounter::Special(WildKind::Roaming) {
            prepare_roamer(emu, rules.map.unwrap_or(crate::map::ROUTE_42))?;
        }
        wild_opponent(emu)?;
        emu.call("LoadTileMapToTempTileMap")?;
    }
    emu.write("wRNGState", &seed.to_be_bytes())?;
    emu.begin("DoBattle")?;
    let turn = emu.breakpoint(if matches!(encounter, Encounter::Safari(_)) {
        "SafariBattleTurn"
    } else {
        "BattleTurn"
    })?;
    let crash = emu.breakpoint("Crash")?;
    let deadline = emu.gb.elapsed_dots() + 1800 * crate::emulator::FRAME;
    let player = emu.breakpoint("GetPlayerSwitchTarget")?;
    let opponent = emu.breakpoint("GetEnemySwitchTarget")?;
    let mut choices = crate::turn::Choices {
        replacements: opening.clone(),
        ..Default::default()
    };
    loop {
        let hit = crate::messages::until(emu, &[turn, crash, player, opponent], deadline, trace)?;
        if hit == turn {
            return choices
                .check_used()
                .context("checking replacements before turn 1");
        }
        ensure!(
            hit != crash,
            "game crash before turn 1 at {}",
            emu.location()
        );
        let side = if hit == player {
            crate::Side::Player
        } else {
            crate::Side::Opponent
        };
        trace.log.push_str(&format!(
            "Opening switch: {side:?}, choices {:?}\n",
            choices.replacements
        ));
        crate::turn::replace(emu, side, &mut choices)?;
    }
}

// The first slot represents the specified target. The game uses one byte for its HP.
fn prepare_roamer(emu: &mut Emulator, location: crate::Map) -> Result<()> {
    for label in ["Species", "Level", "Form", "Personality", "Status"] {
        emu.set(
            &format!("wRoamMon1{label}"),
            emu.byte(&format!("wOTPartyMon1{label}"))?,
        )?;
    }
    emu.write("wRoamMon1DVs", &emu.read::<3>("wOTPartyMon1DVs")?)?;
    emu.set(
        "wRoamMon1HP",
        u8::try_from(emu.word("wOTPartyMon1HP")?)
            .context("a roaming opponent needs at most 255 HP")?,
    )?;
    emu.write("wRoamMon1MapGroup", &location.id().to_be_bytes())?;
    emu.write("wRoamMon2MapGroup", &[255; 2])?;
    emu.write("wRoamMon3MapGroup", &[255; 2])?;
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
    if slot != "wContestMon" {
        emu.write(&format!("{slot}OT"), &emu.read::<8>("wPlayerName")?)?;
    }
    emu.set(&format!("{slot}Level"), mon.level)?;
    let happiness = if mon.egg {
        // This byte holds hatch cycles until the Egg hatches.
        ((emu.byte("wBaseEggSteps")? & 0x0f) + 1) * 5
    } else {
        mon.happiness
    };
    emu.set(&format!("{slot}Happiness"), happiness)?;
    emu.set(&format!("{slot}Status"), mon.status.encode()?)?;
    emu.write(
        &format!("{slot}Personality"),
        &[
            personality,
            form | (u8::from(mon.egg) << 6) | (u8::from(mon.female) << 7),
        ],
    )?;
    emu.write(&format!("{slot}EVs"), &mon.evs)?;
    let [h, a, d, s, c, f] = mon.dvs;
    emu.write(&format!("{slot}DVs"), &[h << 4 | a, d << 4 | s, c << 4 | f])?;

    let mut moves = [0; 4];
    let mut pp = [0; 4];
    let table = emu.rom.data("Moves", 255 * 8)?;
    for (i, &movement) in mon.moves.iter().enumerate() {
        let id = movement.id();
        let base = table[(usize::from(id) - 1) * 8 + 5];
        moves[i] = id;
        pp[i] = mon.initial_pp(movement, base)?;
    }
    emu.write(&format!("{slot}Moves"), &moves)?;
    emu.write(&format!("{slot}PP"), &pp)?;

    // Use the game routines for names, experience, and stats.
    // The game uses the form, nature, and effort values for the calculation.
    if slot != "wContestMon" {
        if mon.egg {
            // Use the display name for an Egg. The party record keeps the actual species.
            emu.set("wCurPartySpecies", crate::species::EGG.id() as u8)?;
            emu.set("wCurForm", crate::form::PLAIN)?;
        }
        emu.call("GetPartyPokemonName")?;
        if mon.egg {
            emu.set("wCurPartySpecies", species)?;
            emu.set("wCurForm", form)?;
        }
        let nickname = match mon.encoded_nickname()? {
            Some(tiles) => tiles,
            None => emu.read::<11>("wStringBuffer1")?,
        };
        emu.write(&format!("{slot}Nickname"), &nickname)?;
    }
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
