//! Spawn eggs on spawners: Vanilla changes the mob, the plugin says who may.

use soulshale_plugin::abi::events::interact;
use soulshale_plugin::event::{Event, InteractEvent};
use soulshale_plugin::nbt::{Compound, Nbt};
use soulshale_plugin::{Ctx, ItemStack, Result};

use crate::events::breaking::spawner_at;
use crate::logic::mob::Mob;
use crate::messages::{Arg, Msg};
use crate::permissions::{Action, may};
use crate::state::State;

/// The mobs a spawn egg can set: the one of its name, which this server uses, and the one its
/// data names, which Vanilla uses. Empty for an item that is no spawn egg.
fn egg_mobs(item: &ItemStack) -> Result<Vec<Mob>> {
    let name = item.kind()?.name()?;
    let Some(of_name) = name.strip_suffix("_spawn_egg").and_then(Mob::parse) else {
        return Ok(Vec::new());
    };
    let tree = Compound::from_bytes(&item.to_nbt()?)?;
    let of_data = tree
        .get("components")
        .and_then(Nbt::as_compound)
        .and_then(|c| c.get("minecraft:entity_data"))
        .and_then(Nbt::as_compound)
        .and_then(|data| data.get("id"))
        .and_then(Nbt::as_str)
        .and_then(Mob::parse);
    let mut mobs = vec![of_name];
    mobs.extend(of_data.filter(|mob| !mobs.contains(mob)));
    Ok(mobs)
}

impl State {
    /// A player clicks a block with an item.
    pub fn on_interact(&self, ctx: &Ctx<'_>, e: &mut InteractEvent<'_>) -> Result<()> {
        let Some(game) = self.game() else {
            return Ok(());
        };
        if e.action() != interact::USE_ON_BLOCK || e.state() != game.spawner.0 {
            return Ok(());
        }
        if e.item().is_empty() {
            return Ok(());
        }
        let mobs = egg_mobs(&e.item().to_owned()?)?;
        if mobs.is_empty() {
            return Ok(());
        }
        let current = spawner_at(ctx, e.world(), e.pos())?.mob();
        if mobs.iter().all(|mob| *mob == current) {
            // Nothing would change: the egg is not wasted.
            e.cancel();
            return Ok(());
        }
        let values = self.values();
        let player = e.player();
        let refused = mobs
            .iter()
            .find(|mob| !values.disable_change && !may(player, Action::Change, mob));
        if let Some(mob) = refused {
            e.cancel();
            if values.deny_change {
                self.refuse(player, Msg::DenyChange, &[Arg::Mob(mob)]);
            }
        }
        Ok(())
    }
}
