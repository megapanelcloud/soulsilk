//! The spawner item and the explosions of a broken spawner.

use soulshale_plugin::abi::worlds::explode_flag;
use soulshale_plugin::event::BlockDropEvent;
use soulshale_plugin::scheduler;
use soulshale_plugin::{BlockPos, Ctx, Key, Owner, Player, Result, Uuid, Vec3, WorldHandle};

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
    /// next to it. It is an entity of its own and not one of the block's drops, which a later
    /// handler would not see and could throw away.
    pub fn drop_spawner(
        &self,
        ctx: &Ctx<'_>,
        e: &BlockDropEvent<'_>,
        item_entity: Key,
        item: &str,
    ) -> Result<()> {
        let values = self.values();
        let (player, world, pos) = (e.player(), e.world(), e.pos());
        let tier = self.explosion(player, &values.explosion_silktouch);
        let shield = if tier.is_some() {
            ",Invulnerable:1b"
        } else {
            ""
        };
        let nbt = format!("{{Item:{item},PickupDelay:10s{shield}}}");
        match ctx
            .world(world)
            .spawn(item_entity, centre(pos), 0.0, 0.0, &nbt)
        {
            Ok(entity) if tier.is_some() => {
                scheduler::run_on(Owner::of_entity(entity), SHIELDED_TICKS, move |ctx| {
                    ctx.entity(entity).merge_nbt("{Invulnerable:0b}")
                })?;
            }
            Ok(_) => {}
            // Never give it instead: whoever cancelled the spawn may have handed it out.
            Err(why) => soulshale_plugin::warn!(
                "the spawner item mined at {} {} {} by {} was not spawned: {why}. \
                 SoulSilk gives nothing, another plugin may have collected it",
                pos.x,
                pos.y,
                pos.z,
                Player::new(player).name().unwrap_or_default()
            ),
        }
        if let Some(tier) = tier {
            Self::explode_soon(world, pos, tier)?;
        }
        self.play(player, TAKEN);
        Ok(())
    }
}
