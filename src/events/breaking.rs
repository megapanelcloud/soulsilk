//! Breaking a spawner. The break decides what happens; the spawner item is only made once the
//! block is really gone, which the server tells with the drops. A break that another plugin
//! cancels never gets that far, and two players cannot both remove one block.

use soulshale_plugin::abi::game_mode;
use soulshale_plugin::event::{BlockDropEvent, Event, PlayerBlockEvent};
use soulshale_plugin::nbt::Compound;
use soulshale_plugin::{BlockPos, Ctx, Player, Result, Uuid, WorldHandle, raw};

use crate::logic::rules::{self, Outcome, Tool};
use crate::logic::spawner::Spawner;
use crate::messages::{Arg, Msg};
use crate::permissions::{Action, may};
use crate::random;
use crate::state::{Game, State};

/// A spawner a player is breaking, between the break and its drops.
#[derive(Clone, Debug)]
pub struct Pending {
    /// Its world.
    pub world: WorldHandle,
    /// Its place.
    pub pos: (i32, i32, i32),
    /// Its data.
    pub spawner: Spawner,
    /// What the rules decided.
    pub outcome: Outcome,
}

/// The data of the spawner block at a place.
pub fn spawner_at(ctx: &Ctx<'_>, world: WorldHandle, pos: BlockPos) -> Result<Spawner> {
    let bytes = raw::blocks::entity_nbt_bytes(ctx, world, pos)?;
    Compound::from_bytes(&bytes).map(Spawner::from_block)
}

/// What the player mines with.
fn tool(ctx: &Ctx<'_>, game: &Game, player: Uuid) -> Result<Tool> {
    let item = ctx.entity(player).slot("weapon.mainhand")?;
    if item.is_empty() {
        return Ok(Tool::default());
    }
    Ok(Tool {
        pickaxe: game.is_pickaxe(item.kind()?),
        silk_touch: rules::silk_touch(&Compound::from_bytes(&item.to_nbt()?)?),
    })
}

impl State {
    /// A player breaks a block.
    pub fn on_break(&self, ctx: &Ctx<'_>, e: &mut PlayerBlockEvent<'_>) -> Result<()> {
        let Some(game) = self.game() else {
            return Ok(());
        };
        if e.state() != game.spawner.0 {
            return Ok(());
        }
        let player = e.player();
        self.set_pending(player, None);
        if Player::new(player).info()?.game_mode == game_mode::CREATIVE {
            return Ok(());
        }
        let values = self.values();
        let spawner = spawner_at(ctx, e.world(), e.pos())?;
        let permitted = values.disable_break
            || spawner
                .mobs()
                .iter()
                .all(|mob| may(player, Action::Break, mob));
        let tool = tool(ctx, game, player)?;
        if self.seal.is_none() && permitted && values.rules.takes(tool) {
            // Without the key there is no item to give: the spawner stays.
            e.cancel();
            self.refuse(player, Msg::Unavailable, &[]);
            return Ok(());
        }
        let outcome = values.rules.decide(permitted, tool, random::unit() * 100.0);
        match outcome {
            Outcome::DenyPermission | Outcome::DenyTool => {
                e.cancel();
                if values.deny_break {
                    let msg = if outcome == Outcome::DenyTool {
                        Msg::DenyTool
                    } else {
                        Msg::DenyBreak
                    };
                    self.refuse(player, msg, &[Arg::Mob(&spawner.mob())]);
                }
                return Ok(());
            }
            Outcome::Keep => {
                // Experience and the spawner together would make placing and mining it
                // again an endless source of experience.
                e.set_experience(0);
                e.set_drop_items(true);
            }
            Outcome::Destroy { .. } => {}
        }
        let pos = e.pos();
        self.set_pending(
            player,
            Some(Pending {
                world: e.world(),
                pos: (pos.x, pos.y, pos.z),
                spawner,
                outcome,
            }),
        );
        Ok(())
    }

    /// The block is gone and its drops are about to appear.
    pub fn on_drop(&self, ctx: &Ctx<'_>, e: &mut BlockDropEvent<'_>) -> Result<()> {
        // Only a player's own break carries the block entity.
        if e.block_entity().is_empty() {
            return Ok(());
        }
        let Some(game) = self.game() else {
            return Ok(());
        };
        if e.state() != game.spawner.0 {
            return Ok(());
        }
        let (player, world, pos) = (e.player(), e.world(), e.pos());
        let Some(pending) = self.take_pending(player, world, (pos.x, pos.y, pos.z)) else {
            return Ok(());
        };
        let values = self.values();
        match pending.outcome {
            Outcome::Keep => {
                e.set_experience(0);
                self.drop_spawner(ctx, e, &pending.spawner)?;
            }
            Outcome::Destroy { unlucky } => {
                if unlucky {
                    self.refuse(player, Msg::Unlucky, &[]);
                }
                if let Some(tier) = self.explosion(player, &values.explosion_normal) {
                    Self::explode_soon(world, pos, tier)?;
                }
            }
            Outcome::DenyPermission | Outcome::DenyTool => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_waits_for_drops_compares_places() {
        let pending = Pending {
            world: WorldHandle::NONE,
            pos: (1, 2, 3),
            spawner: Spawner::of(&crate::logic::mob::Mob::empty()),
            outcome: Outcome::Keep,
        };
        let state = State::new(None);
        let player = Uuid::from_u128(7);
        state.set_pending(player, Some(pending));
        assert!(
            state
                .take_pending(player, WorldHandle::NONE, (1, 2, 4))
                .is_none()
        );
        assert!(
            state
                .take_pending(Uuid::from_u128(8), WorldHandle::NONE, (1, 2, 3))
                .is_none()
        );
        assert!(
            state
                .take_pending(player, WorldHandle::NONE, (1, 2, 3))
                .is_some()
        );
        assert!(
            state
                .take_pending(player, WorldHandle::NONE, (1, 2, 3))
                .is_none()
        );
    }
}
