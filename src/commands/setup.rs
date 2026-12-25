//! `/soulsilk setup`: opens spawners to every player, after a confirmation.

use soulshale_plugin::{ClickEvent, HoverEvent, Invocation, Result, Sender};

use super::{refuse, reply};
use crate::messages::{Arg, Msg};
use crate::state::State;

impl State {
    pub(super) fn setup_warning(&self, inv: &Invocation<'_>) -> Result<i32> {
        reply(inv, Msg::SetupWarning, &[])?;
        if matches!(inv.sender(), Sender::Player(_)) {
            let confirm = Msg::SetupConfirm
                .component(&[])
                .click(ClickEvent::RunCommand("/soulsilk setup confirm".to_owned()))
                .hover(HoverEvent::text("/soulsilk setup confirm"));
            inv.reply(&confirm.into())?;
        } else {
            inv.reply(&"Type: soulsilk setup confirm".into())?;
        }
        Ok(1)
    }

    pub(super) fn setup(&self, inv: &Invocation<'_>, open: bool) -> Result<i32> {
        match self.save_setup(open) {
            Ok(()) if open => reply(inv, Msg::SetupDone, &[]),
            Ok(()) => reply(inv, Msg::SetupReverted, &[]),
            Err(e) => {
                let why = e.message().unwrap_or("?").to_owned();
                refuse(inv, Msg::SaveFailed, &[Arg::Text(&why)])
            }
        }
    }
}
