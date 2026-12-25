//! `/soulsilk set <mob>`: changes the spawner the player looks at.

use soulshale_plugin::abi::worlds::{ray_hit, raytrace_flag};
use soulshale_plugin::services::{self, Action as Protected};
use soulshale_plugin::{
    BlockPos, BlockState, Ctx, Invocation, OfflinePlayer, Player, Result, Sender, Uuid, Vec3,
    World, WorldHandle, error, raw,
};

use super::{refuse, reply};
use crate::events::breaking::spawner_at;
use crate::feedback::TAKEN;
use crate::logic::mob::Mob;
use crate::logic::protection::{Access, access};
use crate::logic::spawn_area;
use crate::messages::{Arg, Msg};
use crate::permissions::{Action, may};
use crate::state::State;

/// How far a player can look at a spawner, in blocks.
const REACH: f64 = 6.0;

/// The unit vector of a view.
fn direction(yaw: f32, pitch: f32) -> Vec3 {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    Vec3 {
        x: -yaw.sin() * pitch.cos(),
        y: -pitch.sin(),
        z: yaw.cos() * pitch.cos(),
    }
}

/// The block a player looks at.
fn looked_at(ctx: &Ctx<'_>, player: Uuid) -> Result<Option<(WorldHandle, BlockPos)>> {
    let place = Player::new(player).position()?;
    let to = direction(place.yaw, place.pitch);
    let end = Vec3 {
        x: to.x.mul_add(REACH, place.eye.x),
        y: to.y.mul_add(REACH, place.eye.y),
        z: to.z.mul_add(REACH, place.eye.z),
    };
    let hit = ctx.world(place.world).raytrace(
        place.eye,
        end,
        raytrace_flag::BLOCKS | raytrace_flag::OUTLINE,
        player,
    )?;
    Ok((hit.kind == ray_hit::BLOCK).then_some((place.world, hit.block)))
}

/// Whether the server's spawn protection keeps a player from a block. It guards the overworld,
/// lets operators through and is off without any; no plugin is asked for it.
fn spawn_protected(
    ctx: &Ctx<'_>,
    player: Uuid,
    handle: WorldHandle,
    pos: BlockPos,
) -> Result<bool> {
    let radius = raw::server::spawn_protection()?;
    if radius <= 0 || World(handle).dimension()? != "minecraft:overworld" {
        return Ok(false);
    }
    let operators = OfflinePlayer::operators()?;
    if operators.is_empty()
        || operators
            .iter()
            .any(|o| o.uuid.to_u128() == player.to_u128())
    {
        return Ok(false);
    }
    let spawn = ctx.world(handle).spawn_point()?.pos;
    Ok(spawn_area::covers(
        (spawn.x, spawn.z),
        radius,
        (pos.x, pos.z),
    ))
}

/// Gives the spawner at a place another mob; mobs of a custom map go with the old one.
fn change(
    ctx: &Ctx<'_>,
    world: WorldHandle,
    pos: BlockPos,
    spawner: BlockState,
    mob: &Mob,
) -> Result<()> {
    let target = ctx.world(world);
    if let Some(id) = mob.id() {
        let block = target.block_entity_at(pos);
        block.set_spawned_type(&id)?;
        return block.merge_nbt("{SpawnPotentials:[]}");
    }
    // A merge cannot remove a mob: the block is made anew with everything else.
    let data = spawner_at(ctx, world, pos)?.without_mob();
    target.set_block_quietly(pos, BlockState(0))?;
    target.set_block_quietly(pos, spawner)?;
    raw::blocks::merge_entity_nbt_bytes(ctx, world, pos, &data.to_bytes())
}

impl State {
    pub(super) fn set(&self, ctx: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
        let Some(game) = self.game() else {
            return Ok(0);
        };
        let Sender::Player(player) = inv.sender() else {
            return refuse(inv, Msg::PlayersOnly, &[]);
        };
        let typed = inv.string("mob").unwrap_or_default();
        let Some(mob) = game.mob(typed) else {
            return refuse(inv, Msg::UnknownMob, &[Arg::Text(typed)]);
        };
        if !may(player, Action::Set, &mob) {
            return refuse(inv, Msg::DenyCommandMob, &[Arg::Mob(&mob)]);
        }
        let Some((world, pos)) = looked_at(ctx, player)? else {
            return refuse(inv, Msg::NoTarget, &[]);
        };
        if ctx.world(world).block(pos)? != game.spawner {
            return refuse(inv, Msg::NoTarget, &[]);
        }
        match access(spawn_protected(ctx, player, world, pos), || {
            services::may(Some(player), Protected::Place, World(world), pos)
        }) {
            Access::Granted => {}
            Access::Protected => return refuse(inv, Msg::Protected, &[]),
            Access::Unknown(why) => {
                error!("cannot ask whether a spawner is protected, it stays as it is: {why}");
                return refuse(inv, Msg::Unavailable, &[]);
            }
        }
        if spawner_at(ctx, world, pos)?.mobs() == [mob.clone()] {
            return refuse(inv, Msg::SetUnchanged, &[Arg::Mob(&mob)]);
        }
        change(ctx, world, pos, game.spawner, &mob)?;
        self.play(player, TAKEN);
        reply(inv, Msg::SetDone, &[Arg::Mob(&mob)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_point_where_players_look() {
        let near = |v: Vec3, x: f64, y: f64, z: f64| {
            (v.x - x).abs() < 1e-9 && (v.y - y).abs() < 1e-9 && (v.z - z).abs() < 1e-9
        };
        assert!(near(direction(0.0, 0.0), 0.0, 0.0, 1.0), "south");
        assert!(near(direction(90.0, 0.0), -1.0, 0.0, 0.0), "west");
        assert!(near(direction(0.0, 90.0), 0.0, -1.0, 0.0), "down");
    }
}
