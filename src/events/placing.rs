//! Placing a spawner item. The server asks before it sets the block, so the block and its data
//! are written in one step here: there is no moment with an empty spawner in the world.

use soulshale_plugin::event::{Event, PlayerBlockEvent};
use soulshale_plugin::{Ctx, DataHolder, Result, raw};

use crate::feedback::TAKEN;
use crate::items::{self, DATA_KEY, Read};
use crate::logic::spawner::Spawner;
use crate::messages::{Arg, Msg};
use crate::permissions::{Action, may};
use crate::random;
use crate::state::State;

/// Writes the spawner block with the data.
fn write(state: &State, ctx: &Ctx<'_>, e: &PlayerBlockEvent<'_>, spawner: &Spawner) -> Result<()> {
    let Some(game) = state.game() else {
        return Ok(());
    };
    ctx.world(e.world()).set_block(e.pos(), game.spawner)?;
    let data = spawner.placed(random::number()).to_bytes();
    raw::blocks::merge_entity_nbt_bytes(ctx, e.world(), e.pos(), &data)
}

impl State {
    /// A player places a block.
    pub fn on_place(&self, ctx: &Ctx<'_>, e: &mut PlayerBlockEvent<'_>) -> Result<()> {
        let Some(game) = self.game() else {
            return Ok(());
        };
        if e.state() != game.spawner.0 {
            return Ok(());
        }
        let item = e.item().to_owned()?;
        let values = self.values();
        let player = e.player();
        let accept = values.accept_silkspawners;
        let known = |mob: &_| game.holds(mob);
        // An item whose data cannot be read would be placed as an empty spawner.
        let read = items::read(&item, self.seal.as_ref(), accept, known).unwrap_or_else(|why| {
            soulshale_plugin::warn!("cannot read a spawner item, it is refused: {why}");
            Read::Unverified
        });
        let spawner = match read {
            Read::Plain => return Ok(()),
            Read::Unverified => {
                e.cancel();
                let broken = self.seal.is_none() && item.has_data(DATA_KEY)?;
                let msg = if broken {
                    Msg::Unavailable
                } else {
                    Msg::Unverified
                };
                self.refuse(player, msg, &[]);
                return Ok(());
            }
            Read::Spawner(spawner) => spawner,
        };
        let refused = spawner
            .mobs()
            .into_iter()
            .find(|mob| !values.disable_place && !may(player, Action::Place, mob));
        if let Some(mob) = refused {
            e.cancel();
            if values.deny_place {
                self.refuse(player, Msg::DenyPlace, &[Arg::Mob(&mob)]);
            }
            return Ok(());
        }
        if let Err(error) = write(self, ctx, e, &spawner) {
            soulshale_plugin::error!("cannot place a spawner: {error}");
            e.cancel();
            self.refuse(player, Msg::Unavailable, &[]);
            return Ok(());
        }
        self.play(player, TAKEN);
        Ok(())
    }
}
