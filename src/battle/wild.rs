//! The game stores the contest entry and the roaming opponent outside the active teams.
use super::{Battle, Member, setup::Encounter};
use crate::{Species, Status, WildKind};
use anyhow::{Context, Result, ensure};

/// The game updates this record at the end of a roaming encounter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roamer {
    pub species: Species,
    pub hp: u8,
    pub status: Status,
}

impl Battle {
    /// Read the saved opponent. After a capture or a knockout, `finish` clears this record.
    pub fn roamer(&self) -> Result<Option<Roamer>> {
        ensure!(
            self.encounter == Encounter::Special(WildKind::Roaming),
            "this battle has no roaming opponent"
        );
        let low = self.emu.byte("wRoamMon1Species")?;
        if low == 0 {
            return Ok(None);
        }
        let form = self.emu.byte("wRoamMon1Form")?;
        let id = u16::from(low) | (u16::from(form & 0x20) << 3);
        Ok(Some(Roamer {
            species: Species::from_id(id).context("unknown roaming species")?,
            hp: self.emu.byte("wRoamMon1HP")?,
            status: Status::decode(self.emu.byte("wRoamMon1Status")?)?,
        }))
    }

    fn check_contest(&self) -> Result<()> {
        ensure!(
            matches!(self.encounter, Encounter::Contest(_)),
            "this battle is outside the contest"
        );
        Ok(())
    }

    /// Return the current contest entry, if there is one.
    pub fn contest_entry(&self) -> Result<Option<Member>> {
        self.check_contest()?;
        if self.emu.byte("wContestMonSpecies")? == 0 {
            return Ok(None);
        }
        Ok(Some(Member::read(&self.emu, "wContestMon")?))
    }

    /// Get the number of Park Balls that remain.
    pub fn park_balls(&self) -> Result<u8> {
        self.check_contest()?;
        self.emu.byte("wParkBallsRemaining")
    }

    /// Keep the earlier contest entry when the game offers a replacement.
    pub fn keep_entry(&mut self) -> &mut Self {
        self.choices.contest.push_back(false);
        self
    }

    /// Use the new capture as the contest entry.
    pub fn replace_entry(&mut self) -> &mut Self {
        self.choices.contest.push_back(true);
        self
    }
}
