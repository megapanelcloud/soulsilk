//! The spawner item and the explosions of a broken spawner.

use std::cell::Cell;

use soulshale_plugin::abi::worlds::{explode_flag, ray_hit, raytrace_flag};
use soulshale_plugin::event::{BlockDropEvent, ExplodeEvent};
use soulshale_plugin::scheduler;
use soulshale_plugin::{
    BlockPos, Ctx, Damage, Key, Owner, Player, Result, Uuid, Vec3, WorldHandle,
};

use crate::feedback::TAKEN;
use crate::logic::blast;
use crate::logic::explosion::{self, Tier};
use crate::random;
use crate::state::State;

/// Ticks a dropped spawner stays unharmed by the explosion next to it.
const SHIELDED_TICKS: u64 = 20;

thread_local! {
    /// The player whose spawner explosion this thread is setting off; 0 outside of one.
    static BLASTING: Cell<u128> = const { Cell::new(0) };
}

fn centre(pos: BlockPos) -> Vec3 {
    let middle = |v: i32| f64::from(v) + 0.5;
    Vec3 {
        x: middle(pos.x),
        y: middle(pos.y),
        z: middle(pos.z),
    }
}

/// Does to a player what the explosion does to everyone else in its reach.
fn hurt(ctx: &Ctx<'_>, world: WorldHandle, player: Uuid, center: Vec3, radius: f32) -> Result<()> {
    let place = Player::new(player).position()?;
    let point = |v: Vec3| [v.x, v.y, v.z];
    let points = blast::body_points(point(place.pos), place.eye.y - place.pos.y);
    let mut open = 0_u32;
    for &[x, y, z] in &points {
        let from = Vec3 { x, y, z };
        let ray = ctx
            .world(world)
            .raytrace(from, center, raytrace_flag::BLOCKS, player)?;
        open += u32::from(ray.kind != ray_hit::BLOCK);
    }
    let seen = f64::from(open) / f64::from(u32::try_from(points.len()).unwrap_or(u32::MAX));
    let body = ctx.entity(player);
    let resistance = body
        .attribute(Key::of("minecraft:explosion_knockback_resistance")?)?
        .value;
    let Some(hit) = blast::hit(
        point(center),
        point(place.pos),
        point(place.eye),
        radius,
        seen,
        resistance,
    ) else {
        return Ok(());
    };
    let kind = Damage::of(Key::of("minecraft:explosion")?).from_pos(center);
    if body.damage(hit.damage, &kind)? {
        let [x, y, z] = hit.velocity;
        body.set_velocity(Vec3 { x, y, z })?;
    }
    Ok(())
}

/// The server leaves the source of an explosion unhurt. The player who set one off by breaking
/// a spawner is hurt here, unless another plugin called the explosion off.
pub fn on_explosion(ctx: &Ctx<'_>, e: &mut ExplodeEvent<'_>) -> Result<()> {
    let source = e.source();
    if source.to_u128() == 0 || source.to_u128() != BLASTING.get() {
        return Ok(());
    }
    // Once, also if the hurt sets off another explosion.
    BLASTING.set(0);
    hurt(ctx, e.world(), source, e.center(), e.radius())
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

    /// Sets the explosion of a player off in the next tick, when the block is gone. It counts
    /// as theirs, so that protection plugins see who it was.
    pub fn explode_soon(player: Uuid, world: WorldHandle, pos: BlockPos, tier: Tier) -> Result<()> {
        scheduler::run_on(Owner::World(world), 1, move |ctx| {
            let mut flags = 0;
            if tier.break_blocks {
                flags |= explode_flag::BREAK_BLOCKS;
            }
            if tier.fire {
                flags |= explode_flag::FIRE;
            }
            BLASTING.set(player.to_u128());
            let done = ctx
                .world(world)
                .explode(centre(pos), tier.power, flags, player);
            BLASTING.set(0);
            done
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
            Self::explode_soon(player, world, pos, tier)?;
        }
        self.play(player, TAKEN);
        Ok(())
    }
}
