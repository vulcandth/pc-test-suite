//! The game checks the Pokédex, the capture rate, and each shake of the ball.
use crate::{Emulator, Species, artifacts::Trace, form};
use anyhow::{Context, Result, ensure};
use vibe_emu_core::debug::Register;

/// The entries for one species and form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Registration {
    pub seen: bool,
    pub caught: bool,
}

pub(crate) fn register(emu: &mut Emulator, species: Species, form: u8) -> Result<()> {
    select(emu, species, form)?;
    emu.call("SetSeenAndCaughtMon")?;
    Ok(())
}

fn select(emu: &mut Emulator, species: Species, form: u8) -> Result<()> {
    ensure!(
        species != crate::species::EGG,
        "an egg has no Pokédex entry"
    );
    ensure!((1..=31).contains(&form), "form must be in 1..=31");
    let [high, low] = species.id().to_be_bytes();
    emu.register(Register::BC, u16::from_be_bytes([form | (high << 5), low]));
    Ok(())
}

pub(crate) fn registration(emu: &Emulator, species: Species, form: u8) -> Result<Registration> {
    let mut copy = emu.fork()?;
    select(&mut copy, species, form)?;
    let seen = copy.call("CheckSeenMon")?.a != 0;
    select(&mut copy, species, form)?;
    let caught = copy.call("CheckCaughtMon")?.a != 0;
    Ok(Registration { seen, caught })
}

pub(crate) fn boxed(emu: &Emulator, box_number: u8, slot: u8) -> Result<Option<crate::Member>> {
    // NUM_BOXES and MONS_PER_BOX in constants/pokemon_data_constants.asm.
    ensure!(
        (1..=20).contains(&box_number),
        "box number must be in 1..=20"
    );
    ensure!((1..=20).contains(&slot), "box slot must be in 1..=20");
    let mut copy = emu.fork()?;
    copy.register(Register::BC, u16::from_be_bytes([box_number, slot]));
    let cpu = copy.call("GetStorageBoxMon")?;
    ensure!(
        cpu.f & 0x10 == 0,
        "invalid record in box {box_number}, slot {slot}"
    );
    if cpu.f & 0x80 != 0 {
        return Ok(None);
    }
    Ok(Some(crate::Member::read(&copy, "wTempMon")?))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Collection {
    pub species: Vec<Species>,
    pub target: bool,
    pub charm: bool,
}

impl Collection {
    pub(crate) fn prepare(&self, emu: &mut Emulator) -> Result<()> {
        if self.charm {
            // CATCH_CHARM in constants/item_constants.asm.
            emu.set("wCurKeyItem", 0x26)?;
            let cpu = emu.call("ReceiveKeyItem")?;
            ensure!(cpu.f & 0x10 != 0, "cannot add the Catch Charm");
        }
        for &species in &self.species {
            register(emu, species, form::PLAIN)?;
        }
        if self.target {
            let species = emu.byte("wOTPartyMon1Species")?;
            let form = emu.byte("wOTPartyMon1Form")? & 0x3f;
            emu.register(Register::BC, u16::from_be_bytes([form, species]));
            emu.call("SetSeenAndCaughtMon")?;
        }
        Ok(())
    }
}

/// The values that the game used for one ball throw.
/// A roll must be less than its limit to succeed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Capture {
    /// The number of species in the Pokédex before the throw.
    pub owned: u16,
    pub critical_limit: u8,
    pub critical_roll: u8,
    pub critical: bool,
    /// A guaranteed catch does not need a shake check.
    pub shake_limit: Option<u8>,
    /// Include the last check if the target escapes.
    pub shake_rolls: Vec<u8>,
}

impl Capture {
    pub(crate) fn start(
        emu: &mut Emulator,
        deadline: u64,
        trace: &mut Trace,
        roll: Option<u8>,
    ) -> Result<Self> {
        let (limit, byte) = check(emu, deadline, roll, |emu| emu.gb.inspect().cpu().d)?;
        let owned = emu.word("wTempDexOwn")?;
        trace.log.push_str(&format!(
            "Critical capture: {owned} species, limit {limit}, roll {byte}, override {}\n",
            roll.is_some()
        ));
        Ok(Self {
            owned,
            critical_limit: limit,
            critical_roll: byte,
            ..Self::default()
        })
    }

    pub(crate) fn shake(
        &mut self,
        emu: &mut Emulator,
        deadline: u64,
        trace: &mut Trace,
        roll: Option<u8>,
    ) -> Result<()> {
        let (limit, byte) = check(emu, deadline, roll, |emu| emu.gb.inspect().cpu().b)?;
        self.shake_limit = Some(limit);
        self.shake_rolls.push(byte);
        trace.log.push_str(&format!(
            "Shake {}: limit {limit}, roll {byte}, override {}\n",
            self.shake_rolls.len(),
            roll.is_some()
        ));
        Ok(())
    }
}

// Stop at Random within the selected capture routine. Other random calls stay in the game.
fn check(
    emu: &mut Emulator,
    deadline: u64,
    roll: Option<u8>,
    limit: impl FnOnce(&Emulator) -> u8,
) -> Result<(u8, u8)> {
    let random = emu.breakpoint("Random")?;
    let crash = emu.breakpoint("Crash")?;
    ensure!(
        emu.until(&[random, crash], deadline)? == random,
        "game crash before a capture check"
    );
    let value = limit(emu);
    let done = emu.caller()?;
    if let Some(byte) = roll {
        emu.ret(byte, 0)?;
    } else {
        emu.gb.step();
    }
    ensure!(
        emu.until(&[done, crash], deadline)? == done,
        "game crash during a capture check"
    );
    Ok((value, emu.gb.inspect().cpu().a))
}

pub(crate) const HOOKS: &[&str] = &[
    "GetPokeBallWobble.Function",
    "GetPokeBallWobble.checkwobble",
    "CheckCriticalCapture",
];

/// One throw can reach several game routines. Keep all the values for the same throw.
#[derive(Default)]
pub(crate) struct Throw {
    pub rate: Option<u8>,
    pub capture: Option<Capture>,
}

impl Throw {
    pub fn handle(
        &mut self,
        label: &str,
        emu: &mut Emulator,
        choices: &mut crate::turn::Choices,
        deadline: u64,
        trace: &mut Trace,
    ) -> Result<()> {
        match label {
            "CheckCriticalCapture" => {
                let value = emu.byte("wFinalCatchRate")?;
                trace.log.push_str(&format!(
                    "Catch rate: {value}, base {}, time {}, environment {}, battle type {}, turn {}\n",
                    emu.byte("wEnemyMonCatchRate")?, emu.byte("wTimeOfDay")?,
                    emu.byte("wEnvironment")?, emu.byte("wBattleType")?, emu.byte("wTotalBattleTurns")?,
                ));
                self.rate = Some(value);
                self.capture = Some(crate::Capture::start(
                    emu,
                    deadline,
                    trace,
                    choices.critical_capture.pop_front(),
                )?);
            }
            "GetPokeBallWobble.Function" => {
                let record = self.capture.as_mut().context("unexpected ball animation")?;
                if emu.byte("wThrownBallWobbleCount")? & 0x10 != 0 {
                    record.critical = true;
                    trace.log.push_str("Critical capture selected\n");
                }
                emu.gb.step();
            }
            "GetPokeBallWobble.checkwobble" => {
                self.capture
                    .as_mut()
                    .context("unexpected ball shake")?
                    .shake(emu, deadline, trace, choices.shakes.pop_front())?;
            }

            _ => unreachable!(),
        }
        Ok(())
    }
}
