//! Answer a move prompt if all four move slots are full.
use crate::{Emulator, Move, artifacts::Trace};
use anyhow::{Context, Result, ensure};

#[derive(Debug)]
pub(crate) struct Choice {
    pub new_move: Move,
    pub replace: Option<Move>,
}

impl Choice {
    pub fn select(self, emu: &mut Emulator, deadline: u64, trace: &mut Trace) -> Result<()> {
        let offered = Move::from_id(emu.byte("wPutativeTMHMMove")?).context("invalid new move")?;
        let member = emu.byte("wCurPartyMon")? + 1;
        trace.log.push_str(&format!(
            "Player slot {member}: offered {offered:?}, choice {self:?}\n"
        ));
        ensure!(
            offered == self.new_move,
            "expected {:?}, game offered {offered:?}",
            self.new_move
        );
        let prompt = emu.breakpoint("YesNoBox")?;
        let select = emu.breakpoint("ChooseMoveToForget")?;
        let crash = emu.breakpoint("Crash")?;
        let next = |emu: &mut Emulator, trace: &mut Trace| {
            crate::messages::until(emu, &[prompt, select, crash], deadline, trace)
        };
        ensure!(
            next(emu, trace)? == prompt,
            "no confirmation for {offered:?}"
        );
        if let Some(old) = self.replace {
            crate::messages::select_row(emu, 1, deadline, trace, "forget-move.png")?;
            ensure!(next(emu, trace)? == select, "no selection for {offered:?}");
            let moves = emu.read::<4>("wListMoves_MoveIndicesBuffer")?;
            let slot = moves
                .iter()
                .position(|&id| id == old.id())
                .with_context(|| format!("player slot {member} does not know {old:?}"))?;
            emu.set("wMoveScreenSelectedMove", old.id())?;
            emu.ret(slot as u8 + 1, 0)
        } else {
            crate::messages::select_row(emu, 2, deadline, trace, "forget-move.png")?;
            ensure!(
                next(emu, trace)? == prompt,
                "no cancellation prompt for {offered:?}"
            );
            crate::messages::select_row(emu, 1, deadline, trace, "stop-learning.png")
        }
    }
}
