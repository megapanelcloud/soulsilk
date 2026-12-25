//! What a player sees and hears from the plugin.

use soulshale_plugin::abi::players::sound_source;
use soulshale_plugin::{Player, Result, Uuid};

use crate::messages::{Arg, Msg, prefixed};
use crate::state::State;

/// The sound of a refusal.
const DENIED: (&str, f32) = ("minecraft:block.note_block.bass", 0.8);
/// The sound of a spawner that is taken along or set down.
pub const TAKEN: (&str, f32) = ("minecraft:block.amethyst_block.chime", 1.0);
/// The sound of a spawner the drop chance destroyed.
const SHATTERED: (&str, f32) = ("minecraft:block.glass.break", 0.7);

impl State {
    /// Refuses something: a line above the hotbar, which the next one replaces, and a sound.
    pub fn refuse(&self, player: Uuid, msg: Msg, args: &[Arg<'_>]) {
        let sound = if msg == Msg::Unlucky {
            SHATTERED
        } else {
            DENIED
        };
        let _: Result<()> = Player::new(player).action_bar(msg.component(args));
        self.play(player, sound);
    }

    /// A chat line behind the plugin's name.
    pub fn tell(player: Uuid, msg: Msg, args: &[Arg<'_>]) {
        let _: Result<()> = Player::new(player).send(prefixed(msg.component(args)));
    }

    /// Plays a short sound for one player, unless the config turns sounds off.
    pub fn play(&self, player: Uuid, (name, pitch): (&str, f32)) {
        if !self.values().sounds {
            return;
        }
        let to = Player::new(player);
        if let Ok(place) = to.position() {
            let _: Result<()> = to.sound(name, sound_source::BLOCK, place.eye, 0.8, pitch);
        }
    }
}
