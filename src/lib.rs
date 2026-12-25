//! SoulSilk: mine monster spawners with Silk Touch and place them again, mob and settings
//! included.
//!
//! A native SoulShale port of the Bukkit plugin SilkSpawners (version 2) by Cornelius May and
//! contributors (MIT licence, see `LICENSE` and `NOTICE`).

use std::sync::Arc;

use soulshale_plugin::event;
use soulshale_plugin::{
    Concurrent, ConcurrentPlugin, Ctx, Load, PermissionDefault, Priority, Result, data_dir,
};

use crate::logic::seal::Key;
use crate::permissions as node;
use crate::state::State;

pub mod commands;
pub mod config;
pub mod events;
pub mod feedback;
pub mod items;
pub mod logic;
pub mod messages;
pub mod permissions;
pub mod placeholders;
pub mod random;
pub mod state;
pub mod storage;

/// The plugin.
#[derive(Debug)]
pub struct SoulSilk(Arc<State>);

/// Registers the nodes. All of them are for operators until `setup` or a permission plugin
/// says otherwise.
fn register_permissions(load: &mut Load<SoulSilk, Concurrent>) -> Result<()> {
    let fixed = [
        node::EXPLOSION,
        node::GIVE,
        node::SET,
        node::EXPLOSION_COMMAND,
        node::SETUP,
        node::RELOAD,
        node::ENTITIES,
        node::VERSION,
    ];
    for node in fixed {
        load.permission(node, PermissionDefault::Op)?;
    }
    for action in node::Action::ALL {
        load.permission(&action.all(), PermissionDefault::Op)?;
    }
    Ok(())
}

fn register_events(load: &mut Load<SoulSilk, Concurrent>) -> Result<()> {
    // After protection plugins, so that a refused break or placement stays refused.
    load.on::<event::BlockBreak>()
        .priority(Priority::HIGHEST)
        .ignore_cancelled()
        .nested()
        .handle(|p, ctx, e| p.0.on_break(ctx, e))?;
    load.on::<event::BlockDamage>()
        .priority(Priority::HIGHEST)
        .ignore_cancelled()
        .nested()
        .handle(|p, ctx, e| p.0.on_damage(ctx, e))?;
    // Cancelled or not: the block is gone by now, so a spawner that was taken is due.
    load.on::<event::BlockDrop>()
        .nested()
        .handle(|p, ctx, e| p.0.on_drop(ctx, e))?;
    load.on::<event::BlockPlace>()
        .priority(Priority::HIGHEST)
        .ignore_cancelled()
        .nested()
        .handle(|p, ctx, e| p.0.on_place(ctx, e))?;
    load.on::<event::PlayerInteract>()
        .priority(Priority::HIGHEST)
        .ignore_cancelled()
        .nested()
        .handle(|p, ctx, e| p.0.on_interact(ctx, e))?;
    // Last, when no plugin can call the explosion off any more.
    load.on::<event::EntityExplode>()
        .priority(Priority::MONITOR)
        .ignore_cancelled()
        .nested()
        .handle(|_, ctx, e| events::explosion::on_explosion(ctx, e))?;
    load.on::<event::PlayerLeave>().handle(|p, _, e| {
        p.0.forget(e.player());
        Ok(())
    })?;
    Ok(())
}

impl ConcurrentPlugin for SoulSilk {
    fn load(load: &mut Load<Self, Concurrent>) -> Result<Self> {
        register_permissions(load)?;
        // Without the plugin mined spawners are lost: a broken file means the defaults.
        if let Err(e) = load.config(config::DEFAULTS) {
            soulshale_plugin::error!(
                "config.toml: {e}; the default settings are used until /soulsilk reload"
            );
        }
        let key: Option<Key> = data_dir()
            .map_err(|e| e.to_string())
            .and_then(|folder| storage::load_key(&folder))
            .map(|(key, made)| {
                if made {
                    soulshale_plugin::warn!(
                        "made a new {}. Expected on the first start; otherwise restore the old \
                         one from a backup, or spawner items sealed with it cannot be placed",
                        storage::KEY_FILE
                    );
                }
                key
            })
            .inspect_err(|e| {
                soulshale_plugin::error!("{e}; spawners can neither be mined nor placed");
            })
            .ok();
        let state = Arc::new(State::new(key));
        register_events(load)?;
        commands::register(load)?;
        placeholders::register(&state)?;
        Ok(SoulSilk(state))
    }

    fn enable(&self, _ctx: &Ctx<'_>) -> Result<()> {
        self.0.enable()
    }
}

soulshale_plugin::export_plugin!(concurrent SoulSilk);
