//! The game adds items to the Bag and applies each item effect.
use crate::{Action, Emulator, Item, Side, item};
use anyhow::{Context, Result, ensure};
use vibe_emu_core::debug::Register;

/// Use an item from the Bag. The active member is the default target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct ItemUse {
    pub(crate) item: Item,
    slot: Option<u8>,
}

pub fn use_item(item: Item) -> ItemUse {
    ItemUse { item, slot: None }
}

impl ItemUse {
    /// Select a party member. The first slot is 1.
    pub fn on(mut self, slot: u8) -> Self {
        self.slot = Some(slot);
        self
    }

    pub(crate) fn validate(self, emu: &Emulator) -> Result<()> {
        ensure!(
            quantity(emu, self.item)? > 0,
            "no {:?} in the Bag",
            self.item
        );
        ensure!(
            Item::BAG_ITEMS.contains(&self.item),
            "{:?} has no Use command in battle",
            self.item
        );
        if let Some(slot) = self.slot {
            crate::state::party(emu, Side::Player, slot)?;
        }
        Ok(())
    }
}

impl From<ItemUse> for Action {
    fn from(selection: ItemUse) -> Self {
        Self::Item(selection)
    }
}

const POCKETS: [&str; 4] = ["wNumItems", "wNumMedicine", "wNumBalls", "wNumBerries"];

pub(crate) fn prepare(emu: &mut Emulator, bag: &[(Item, u8)]) -> Result<()> {
    for pocket in POCKETS {
        // Each pocket has a count, pairs of item IDs and quantities, and a terminator.
        emu.write(pocket, &[0, 0xff])?;
    }
    for &(item, count) in bag {
        ensure!(item != item::NO_ITEM, "NO_ITEM cannot go in the Bag");
        ensure!((1..=99).contains(&count), "item quantity must be 1..=99");
        emu.set("wCurItem", item.id())?;
        emu.set("wItemQuantityChangeBuffer", count)?;
        emu.register(Register::HL, emu.rom.symbol("wNumItems")?.address);
        let cpu = emu.call("ReceiveItem")?;
        ensure!(cpu.f & 0x10 != 0, "cannot put {count} {item:?} in the Bag");
    }
    Ok(())
}

fn stacks(emu: &Emulator, item: Item) -> Result<Vec<(u8, u8)>> {
    let mut found = Vec::new();
    for pocket in POCKETS {
        // The largest pocket holds 75 stacks. Ignore data after the terminator.
        let bytes = emu.read::<152>(pocket)?;
        let end = 1 + 2 * usize::from(bytes[0]);
        ensure!(bytes.get(end) == Some(&0xff), "invalid Bag pocket {pocket}");
        for (index, &[id, count]) in bytes[1..end].as_chunks::<2>().0.iter().enumerate() {
            if id == item.id() {
                found.push((index as u8, count));
            }
        }
    }
    Ok(found)
}

pub(crate) fn quantity(emu: &Emulator, item: Item) -> Result<u16> {
    Ok(stacks(emu, item)?.iter().map(|&(_, n)| u16::from(n)).sum())
}

/// Supply menu choices. The game checks the target, changes the party, and removes the item.
#[derive(Default)]
pub(crate) struct Menu {
    selection: Option<ItemUse>,
    party_open: bool,
    selected: bool,
    before_refusal: Option<u16>,
}

impl Menu {
    pub(crate) fn open(
        &mut self,
        emu: &mut Emulator,
        selection: ItemUse,
        refusal: bool,
    ) -> Result<()> {
        if refusal {
            selection.validate(emu)?;
            self.before_refusal = Some(quantity(emu, selection.item)?);
        }
        self.selection = Some(selection);
        self.selected = false;
        emu.jump("BattleMenu_Pack")
    }

    pub(crate) fn select_item(&self, emu: &mut Emulator) -> Result<()> {
        let item = self.selection.context("unexpected Bag menu")?.item;
        let (index, count) = stacks(emu, item)?
            .into_iter()
            .next()
            .context("empty stack")?;
        emu.set("wCurItem", item.id())?;
        emu.set("wCurItemQuantity", index)?;
        emu.set("wItemQuantityBuffer", count)?;
        emu.jump("ItemSubmenu.Use")
    }

    pub(crate) fn open_party(&mut self, emu: &mut Emulator) -> Result<()> {
        ensure!(self.selection.is_some(), "unexpected party menu");
        self.party_open = true;
        emu.gb.step();
        Ok(())
    }

    pub(crate) fn choose_target(&mut self, emu: &mut Emulator) -> Result<bool> {
        if !self.party_open {
            return Ok(false);
        }
        self.party_open = false;
        let choice = self.selection.context("missing item target")?;
        // A second request means that the game refused the target. Select CANCEL.
        let cursor = if self.selected {
            emu.byte("wPartyCount")? + 1
        } else {
            self.selected = true;
            choice.slot.unwrap_or(Side::Player.slot(emu)?)
        };
        emu.set("wMenuCursorY", cursor)?;
        emu.set("hJoyLast", 1)?;
        emu.ret(1, 0)?;
        Ok(true)
    }

    pub(crate) fn returned(
        &mut self,
        emu: &Emulator,
        trace: &mut crate::artifacts::Trace,
    ) -> Result<()> {
        if let Some(choice) = self.selection.take() {
            let count = self
                .before_refusal
                .take()
                .with_context(|| format!("game refused {choice:?}"))?;
            let after = quantity(emu, choice.item)?;
            trace
                .log
                .push_str(&format!("Refused {choice:?}: {count} -> {after}\n"));
            ensure!(
                after == count,
                "the game refused {choice:?} but changed the quantity from {count} to {after}"
            );
        }
        Ok(())
    }

    pub(crate) fn accepted(&mut self) -> Result<()> {
        let choice = self.selection.take().context("unexpected item result")?;
        ensure!(
            self.before_refusal.is_none(),
            "game accepted {choice:?} instead of a refusal"
        );
        ensure!(
            choice.slot.is_none() || self.selected,
            "{choice:?} needs no party selection"
        );
        Ok(())
    }
}
