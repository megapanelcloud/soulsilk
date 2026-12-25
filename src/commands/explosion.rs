//! `/soulsilk explosion <enable|disable|setting> <player>`.

use soulshale_plugin::{Invocation, Player, Result};

use super::{refuse, reply, visible};
use crate::messages::{Arg, Msg};
use crate::state::State;

impl State {
    /// Switches the explosions of a player until they leave, or tells how they are with
    /// `None`.
    pub(super) fn explosion_command(&self, inv: &Invocation<'_>, on: Option<bool>) -> Result<i32> {
        let Some(&target) = visible(inv, inv.players("player"))?.first() else {
            return refuse(inv, Msg::NoPlayer, &[]);
        };
        let msg = match on {
            Some(true) => Msg::ExplosionEnabled,
            Some(false) => Msg::ExplosionDisabled,
            None if self.explodes(target) => Msg::ExplosionOn,
            None => Msg::ExplosionOff,
        };
        if let Some(on) = on {
            self.set_explodes(target, on);
        }
        let name = Player::new(target).name()?;
        reply(inv, msg, &[Arg::Text(&name)])
    }
}
