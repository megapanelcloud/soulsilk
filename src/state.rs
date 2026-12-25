//! What the handlers share. The server calls the plugin from every world at once; no lock
//! here is held while the server is asked for something.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, RwLock};

use soulshale_plugin::{
    BlockState, Error, Key, Result, Uuid, WorldHandle, raw, registry_entries, tag_entries,
};

use crate::config::{DEFAULTS, ServerConfig, Values};
use crate::events::breaking::Pending;
use crate::items;
use crate::logic::label::Label;
use crate::logic::mob::{EMPTY, Mob};
use crate::logic::seal::Key as SealKey;
use crate::permissions as node;
use crate::storage;

/// Entity types no spawner can spawn.
const NOT_SPAWNABLE: [&str; 3] = ["player", "fishing_bobber", "lightning_bolt"];

/// What is looked up in the game once, when the server starts.
#[derive(Debug)]
pub struct Game {
    /// The one state of the spawner block.
    pub spawner: BlockState,
    /// The item type of the spawner.
    pub item: Key,
    /// The entity type of a dropped item.
    pub item_entity: Key,
    /// The items of `#minecraft:pickaxes`.
    pickaxes: Vec<Key>,
    /// Every mob a spawner can hold, sorted, without the empty one.
    pub mobs: Vec<Mob>,
}

impl Game {
    fn look_up() -> Result<Game> {
        let pickaxes = tag_entries("minecraft:item", "minecraft:pickaxes")?
            .iter()
            .map(|name| Key::of(name))
            .collect::<Result<_>>()?;
        let mut mobs: Vec<Mob> = registry_entries("minecraft:entity_type")?
            .iter()
            .filter_map(|name| Mob::parse(name))
            .filter(|mob| !NOT_SPAWNABLE.contains(&mob.name()))
            .collect();
        mobs.sort();
        Ok(Game {
            spawner: BlockState::parse("minecraft:spawner")?,
            item: Key::of("minecraft:spawner")?,
            item_entity: Key::of("minecraft:item")?,
            pickaxes,
            mobs,
        })
    }

    /// Whether an item type is a pickaxe.
    pub fn is_pickaxe(&self, item: Key) -> bool {
        self.pickaxes.contains(&item)
    }

    /// The mob a player named, `empty` included; `None` for an unknown one.
    pub fn mob(&self, text: &str) -> Option<Mob> {
        Mob::parse(text).filter(|mob| self.holds(mob))
    }

    /// Whether a spawner of this server can hold the mob, or none at all.
    pub fn holds(&self, mob: &Mob) -> bool {
        mob.is_empty() || self.mobs.binary_search(mob).is_ok()
    }

    /// The names a command suggests.
    pub fn mob_names(&self) -> impl Iterator<Item = &str> {
        self.mobs.iter().map(Mob::name).chain([EMPTY])
    }
}

/// The state of the plugin.
#[derive(Debug)]
pub struct State {
    values: RwLock<Arc<Values>>,
    game: OnceLock<Game>,
    /// The seal of spawner items; `None` when the key could not be read.
    pub seal: Option<SealKey>,
    /// Spawners players are breaking, between the break and its drops.
    pending: Mutex<HashMap<u128, Pending>>,
    /// Players whose explosions were switched with the command.
    explosions: Mutex<HashMap<u128, bool>>,
    /// Held while `setup` writes `config.toml`.
    saving: Mutex<()>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl State {
    /// The state before the worlds exist.
    pub fn new(seal: Option<SealKey>) -> State {
        State {
            values: RwLock::default(),
            game: OnceLock::new(),
            seal,
            pending: Mutex::default(),
            explosions: Mutex::default(),
            saving: Mutex::default(),
        }
    }

    /// Looks up what needs the game, and reads the values of the config.
    pub fn enable(&self) -> Result<()> {
        // `enable` runs once.
        let _ = self.game.set(Game::look_up()?);
        self.apply();
        Ok(())
    }

    /// The lookups; `None` before the plugin is enabled.
    pub fn game(&self) -> Option<&Game> {
        self.game.get()
    }

    /// The values of the config.
    pub fn values(&self) -> Arc<Values> {
        Arc::clone(&self.values.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Takes over the config the server has read; `false` when it replaced the item text.
    pub fn apply(&self) -> bool {
        let mut values = Values::read(&ServerConfig, |text| {
            soulshale_plugin::warn!("config.toml: {text}");
        });
        let unusable = items::unusable(&values.label);
        if let Some(why) = &unusable {
            items::report_unusable(why);
            values.label = Label::default();
        }
        *self.values.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(values);
        unusable.is_none()
    }

    /// Reads `config.toml` again. The values stay as they are when it is broken; `false` when
    /// the item text was replaced.
    pub fn reload(&self) -> Result<bool> {
        raw::data::config_load(DEFAULTS)?;
        Ok(self.apply())
    }

    /// Writes the three permission settings of `setup`; a reload applies them. It waits for
    /// the disk, so it does not belong into a callback.
    pub fn save_setup(&self, folder: &Path, open: bool) -> Result<()> {
        let flags = ["disable-break", "disable-place", "disable-change"].map(|key| (key, open));
        let _one_at_a_time = lock(&self.saving);
        storage::save_flags(folder, "permissions", &flags).map_err(Error::msg)
    }

    /// Notes the spawner a player is breaking, or forgets the one of before.
    pub fn set_pending(&self, player: Uuid, pending: Option<Pending>) {
        let mut all = lock(&self.pending);
        match pending {
            Some(pending) => all.insert(player.to_u128(), pending),
            None => all.remove(&player.to_u128()),
        };
    }

    /// Takes the spawner a player broke at a place, once.
    pub fn take_pending(
        &self,
        player: Uuid,
        world: WorldHandle,
        pos: (i32, i32, i32),
    ) -> Option<Pending> {
        let mut all = lock(&self.pending);
        let found = all.get(&player.to_u128())?;
        let same_world =
            (found.world.index, found.world.generation) == (world.index, world.generation);
        if !same_world || found.pos != pos {
            return None;
        }
        all.remove(&player.to_u128())
    }

    /// Whether breaking a spawner sets off explosions for a player.
    pub fn explodes(&self, player: Uuid) -> bool {
        let set = lock(&self.explosions).get(&player.to_u128()).copied();
        set.unwrap_or_else(|| node::has(player, node::EXPLOSION))
    }

    /// Switches the explosions of a player until they leave.
    pub fn set_explodes(&self, player: Uuid, on: bool) {
        lock(&self.explosions).insert(player.to_u128(), on);
    }

    /// Forgets a player who left.
    pub fn forget(&self, player: Uuid) {
        lock(&self.pending).remove(&player.to_u128());
        lock(&self.explosions).remove(&player.to_u128());
    }
}
