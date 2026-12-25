//! `/soulsilk setup`: opens spawners to every player, after a confirmation. The file is written
//! in the background; the answer follows once it is on the disk.

use std::sync::Arc;

use soulshale_plugin::scheduler;
use soulshale_plugin::{
    ClickEvent, Error, HoverEvent, Invocation, Owner, Player, Result, Sender, Uuid, data_dir,
};

use super::reply;
use crate::messages::{Arg, Msg, prefixed};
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
}

/// Tells who asked how it went; the console reads it in the log.
fn answer(asker: Option<Uuid>, msg: Msg, args: &[Arg<'_>]) {
    let Some(player) = asker else {
        soulshale_plugin::info!("{}", msg.english(args));
        return;
    };
    // Whoever left in the meantime needs no answer.
    let _ = Player::new(player).send(prefixed(msg.component(args)));
}

pub(super) fn setup(state: &Arc<State>, inv: &Invocation<'_>, open: bool) -> Result<i32> {
    let folder = data_dir().map_err(|e| Error::msg(e.to_string()))?;
    let asker = match inv.sender() {
        Sender::Player(player) => Some(player),
        _ => None,
    };
    let state = Arc::clone(state);
    scheduler::run_async(move || {
        let saved = state.save_setup(&folder, open);
        let told = scheduler::run_on(Owner::Global, 0, move |_| {
            match saved.and_then(|()| state.reload().map(drop)) {
                Ok(()) if open => answer(asker, Msg::SetupDone, &[]),
                Ok(()) => answer(asker, Msg::SetupReverted, &[]),
                Err(e) => {
                    let why = e.message().unwrap_or("?");
                    answer(asker, Msg::SaveFailed, &[Arg::Text(why)]);
                }
            }
            Ok(())
        });
        if let Err(e) = told {
            soulshale_plugin::warn!("setup: the new settings count after the next reload: {e}");
        }
    })?;
    Ok(1)
}
