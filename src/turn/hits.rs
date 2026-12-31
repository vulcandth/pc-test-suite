//! Record the direct damage from each strike while the game runs.
use super::current_move;
use crate::{Emulator, Move, Side, Type, artifacts::Trace};
use anyhow::{Context, Result, bail, ensure};
use vibe_emu_core::gameboy::Breakpoint;

/// The effect that prevented the target from fainting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Survival {
    Endure,
    Sturdy,
    FocusBand,
    FocusSash,
    Affection,
}

/// One strike in the order of execution. Recoil and residual damage have no entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub user: Side,
    pub movement: Move,
    /// Type in the active move record when the game applies damage.
    pub move_type: Type,
    pub target: Side,
    pub target_slot: u8,
    pub critical: bool,
    pub survival: Option<Survival>,
    pub hit_substitute: bool,
    pub hp_before: u16,
    /// HP immediately after damage and before a healing item can activate.
    pub hp_after: u16,
    /// HP at the end of the damage routine. A berry can increase this value.
    pub hp_after_items: u16,
    pub substitute_before: u16,
    pub substitute_after: u16,
}

impl Hit {
    /// HP that the target lost to this strike.
    pub fn damage(&self) -> u16 {
        self.hp_before.saturating_sub(self.hp_after)
    }

    /// HP that the substitute lost to this strike.
    pub fn substitute_damage(&self) -> u16 {
        self.substitute_before.saturating_sub(self.substitute_after)
    }
}

#[derive(Default)]
pub(crate) struct Hits {
    active: Option<(Hit, Breakpoint)>,
    complete: Vec<Hit>,
}

impl Hits {
    pub(crate) fn begin(&mut self, emu: &Emulator) -> Result<Breakpoint> {
        ensure!(self.active.is_none(), "overlapping calls to TakeDamage");
        let (user, movement) = current_move(emu)?;
        let field = format!("{}MoveStructType", user.names().1);
        let value = emu.byte(&field)?;
        let move_type = Type::from_id(value)
            .with_context(|| format!("invalid move type {value} for {movement:?} in {field}"))?;
        let target = user.other();
        let (mon, prefix, _) = target.names();
        let hp = emu.word(&format!("{mon}HP"))?;
        let sub = crate::state::substitute_hp(emu, prefix)?;
        let state = emu.byte("wMoveHitState")?;
        // BattleCommand_applydamage puts the survival code in B before the call.
        let survival = match emu.gb.inspect().cpu().b {
            0 => None,
            1 => Some(Survival::Endure),
            2 => Some(Survival::Sturdy),
            3 => Some(Survival::FocusBand),
            4 => Some(Survival::FocusSash),
            5 => Some(Survival::Affection),
            code => bail!("unknown survival code {code}"),
        };
        let hit = Hit {
            user,
            movement,
            move_type,
            target,
            target_slot: target.slot(emu)?,
            critical: state & 1 != 0,
            hit_substitute: state & 2 != 0,
            survival,
            hp_before: hp,
            hp_after: hp,
            hp_after_items: hp,
            substitute_before: sub,
            substitute_after: sub,
        };
        // The code after TakeDamage differs between game revisions. Stop at
        // the return address before the caller processes survival effects.
        let done = emu.caller()?;
        self.active = Some((hit, done));
        Ok(done)
    }

    pub(crate) fn returns_at(&self, point: Breakpoint) -> bool {
        matches!(self.active, Some((_, done)) if point == done)
    }

    pub(crate) fn hp_bar(&mut self, emu: &Emulator) -> Result<()> {
        if let Some((hit, _)) = &mut self.active
            && emu
                .caller_in("_SubtractHP", "_SubtractHP.do_subtract")?
                .is_some()
            && emu.byte("hBattleTurn")? == hit.target as u8
        {
            let (mon, _, _) = hit.target.names();
            hit.hp_after = emu.word(&format!("{mon}HP"))?;
        }
        Ok(())
    }

    // The HP bar now shows the damage. The next routine can hide a knockout.
    pub(crate) fn before_recovery(&self, emu: &Emulator, trace: &mut Trace) -> Result<()> {
        if let Some((hit, _)) = &self.active
            && hit.damage() != 0
            && emu.byte("hBattleTurn")? == hit.target as u8
        {
            trace.log.push_str(&format!(
                "Recovery on hit {}: {:?} has {} HP before recovery\n",
                self.complete.len() + 1,
                hit.target,
                hit.hp_after
            ));
            trace.recovery(emu, self.complete.len() + 1);
        }
        Ok(())
    }

    pub(crate) fn end(&mut self, emu: &Emulator, trace: &mut Trace) -> Result<()> {
        let (mut hit, _) = self.active.take().context("missing start of TakeDamage")?;
        let (mon, prefix, _) = hit.target.names();
        hit.hp_after_items = emu.word(&format!("{mon}HP"))?;
        hit.substitute_after = crate::state::substitute_hp(emu, prefix)?;
        self.complete.push(hit);
        trace.log.push_str(&format!(
            "Hit {}: {:?} {:?} -> {:?} slot {}, HP {} -> {}, after items {}, substitute {} -> {}, critical {}, survival {:?}, type {:?}\n",
            self.complete.len(),
            hit.user,
            hit.movement,
            hit.target,
            hit.target_slot,
            hit.hp_before,
            hit.hp_after,
            hit.hp_after_items,
            hit.substitute_before,
            hit.substitute_after,
            hit.critical,
            hit.survival,
            hit.move_type
        ));
        trace.checkpoint(emu, "hit.png");
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<Vec<Hit>> {
        ensure!(self.active.is_none(), "turn ended during a hit");
        Ok(self.complete)
    }
}
