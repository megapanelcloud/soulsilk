//! The spawner item and the explosions of a broken spawner.

use soulshale_plugin::abi::worlds::explode_flag;
use soulshale_plugin::event::BlockDropEvent;
use soulshale_plugin::scheduler;
use soulshale_plugin::{BlockPos, Ctx, ItemStack, Key, Owner, Result, Uuid, Vec3, WorldHandle};

use crate::feedback::TAKEN;
use crate::logic::explosion::{self, Tier};
use crate::random;
use crate::state::State;

/// Ticks a dropped spawner stays unharmed by the explosion next to it.
const SHIELDED_TICKS: u64 = 20;

fn centre(pos: BlockPos) -> Vec3 {
    let middle = |v: i32| f64::from(v) + 0.5;
    Vec3 {
        x: middle(pos.x),
        y: middle(pos.y),
        z: middle(pos.z),
    }
}

impl State {
    /// The explosion a break sets off for a player, if the config and chance say so.
    pub fn explosion(&self, player: Uuid, case: &[Tier]) -> Option<Tier> {
        let tiers = explosion::combined(case, &self.values().explosion_all);
        if tiers.is_empty() || !self.explodes(player) {
            return None;
        }
        explosion::draw(&tiers, random::unit())
    }

    /// Sets an explosion off in the next tick, when the block is gone.
    pub fn explode_soon(world: WorldHandle, pos: BlockPos, tier: Tier) -> Result<()> {
        scheduler::run_on(Owner::World(world), 1, move |ctx| {
            let mut flags = 0;
            if tier.break_blocks {
                flags |= explode_flag::BREAK_BLOCKS;
            }
            if tier.fire {
                flags |= explode_flag::FIRE;
            }
            ctx.world(world)
                .explode(centre(pos), tier.power, flags, Uuid::NIL)
        })?;
        Ok(())
    }

    /// Puts the item of a mined spawner into the world, shielded when an explosion goes off
    /// next to it. It is an entity of its own and not one of the block's drops: a plugin that
    /// takes or replaces those can neither lose nor copy it.
    pub fn drop_spawner(
        &self,
        ctx: &Ctx<'_>,
        e: &BlockDropEvent<'_>,
        item: &ItemStack,
    ) -> Result<()> {
        let values = self.values();
        let player = e.player();
        let tier = self.explosion(player, &values.explosion_silktouch);
        Self::drop_item(ctx, e.world(), e.pos(), player, item, tier.is_some())?;
        if let Some(tier) = tier {
            Self::explode_soon(e.world(), e.pos(), tier)?;
        }
        self.play(player, TAKEN);
        Ok(())
    }

    /// Drops an item, if asked one that no explosion harms for a moment. A server that
    /// refuses the item entity gives it to the player instead.
    fn drop_item(
        ctx: &Ctx<'_>,
        world: WorldHandle,
        pos: BlockPos,
        player: Uuid,
        item: &ItemStack,
        shielded: bool,
    ) -> Result<()> {
        let shield = if shielded { ",Invulnerable:1b" } else { "" };
        let item_type = Key::of("minecraft:item")?;
        let spawned = item.to_snbt().and_then(|snbt| {
            let nbt = format!("{{Item:{snbt},PickupDelay:10s{shield}}}");
            ctx.world(world)
                .spawn(item_type, centre(pos), 0.0, 0.0, &nbt)
        });
        match spawned {
            Ok(entity) if shielded => {
                scheduler::run_on(Owner::of_entity(entity), SHIELDED_TICKS, move |ctx| {
                    ctx.entity(entity).merge_nbt("{Invulnerable:0b}")
                })?;
                Ok(())
            }
            Ok(_) => Ok(()),
            Err(e) => {
                soulshale_plugin::warn!("cannot drop a spawner, giving it to the player: {e}");
                ctx.player(player).give(item)
            }
        }
    }
}
