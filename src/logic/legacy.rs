//! Spawner items of the Bukkit plugin SilkSpawners (version 2), which store the mob and the
//! settings as two texts.

use soulshale_plugin::nbt::{Compound, Nbt};

use super::mob::Mob;
use super::spawner::Spawner;

/// The item data with the mob.
pub const MOB_KEY: &str = "silkspawners:entity";
/// The item data with the settings, `minSpawnDelay=200,maxSpawnDelay=800,...`.
pub const SETTINGS_KEY: &str = "silkspawners:settings";

/// The names of the settings there and in the NBT of a spawner.
const SETTINGS: [(&str, &str); 6] = [
    ("minSpawnDelay", "MinSpawnDelay"),
    ("maxSpawnDelay", "MaxSpawnDelay"),
    ("spawnCount", "SpawnCount"),
    ("maxNearbyEntities", "MaxNearbyEntities"),
    ("requiredPlayerRange", "RequiredPlayerRange"),
    ("spawnRange", "SpawnRange"),
];

/// The spawner such an item carries; `None` for a mob that is no entity type. Settings that
/// do not parse are left out, as SilkSpawners does.
pub fn spawner(mob: &str, settings: Option<&str>) -> Option<Spawner> {
    let mob = Mob::parse(mob)?;
    let mut tree = Compound::new();
    if let Some(id) = mob.id() {
        let entity = Compound::new().with("id", id.as_str());
        let data = Compound::new().with("entity", Nbt::Compound(entity));
        tree.insert("SpawnData", Nbt::Compound(data));
    }
    for (name, value) in settings.and_then(values).unwrap_or_default() {
        tree.insert(name, Nbt::Short(value));
    }
    Some(Spawner::from_block(tree))
}

fn values(text: &str) -> Option<Vec<(&'static str, i16)>> {
    text.split(',')
        .map(|entry| {
            let (name, value) = entry.split_once('=')?;
            let value = value.parse::<i16>().ok().filter(|v| *v >= 0)?;
            let (_, key) = SETTINGS.iter().find(|(there, _)| *there == name)?;
            Some((*key, value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_items_keep_mob_and_settings() {
        let spawner = spawner("zombie", Some("minSpawnDelay=10,spawnCount=4")).unwrap();
        assert_eq!(spawner.mob().name(), "zombie");
        let placed = spawner.placed(0);
        assert_eq!(placed.get("MinSpawnDelay").and_then(Nbt::as_i64), Some(10));
        assert!(placed.get("SpawnCount").is_none(), "Vanilla's value");
    }

    #[test]
    fn broken_values_are_not_taken_over() {
        for text in ["spawnCount=-1", "spawnCount=x", "unknown=1", "spawnCount"] {
            let spawner = spawner("pig", Some(text)).unwrap();
            assert_eq!(spawner, Spawner::of(&Mob::parse("pig").unwrap()), "{text}");
        }
        assert_eq!(spawner("not a mob", None), None);
        assert_eq!(spawner("empty", None), Some(Spawner::of(&Mob::empty())));
    }
}
