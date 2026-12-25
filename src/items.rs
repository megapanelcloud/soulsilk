//! Spawner items: built from the data of a spawner, and read back when they are placed.

use soulshale_plugin::{DataHolder, Error, ItemMeta, ItemStack, Result, Text};

use crate::config::Values;
use crate::logic::legacy;
use crate::logic::mob::Mob;
use crate::logic::seal::Key;
use crate::logic::spawner::Spawner;

/// The item data with the spawner.
pub const DATA_KEY: &str = "soulsilk:spawner";
/// The item data with its seal.
pub const SEAL_KEY: &str = "soulsilk:seal";

/// What an item holds.
#[derive(Debug, PartialEq)]
pub enum Read {
    /// No spawner of this plugin: Vanilla's business.
    Plain,
    /// Data this server did not write.
    Unverified,
    /// A spawner to place.
    Spawner(Spawner),
}

/// A name or lore line of the config with the mob in it. Items are not upright by default, and
/// the game's client translates the mob.
pub fn markup(template: &str, mob: &Mob) -> String {
    let name = if mob.is_empty() {
        "Empty".to_owned()
    } else {
        format!("<lang:{}>", mob.translation_key())
    };
    format!("<!italic>{}", template.replace("{entity}", &name))
}

/// A stack of spawner items.
pub fn build(values: &Values, key: &Key, spawner: &Spawner, count: u32) -> Result<ItemStack> {
    let mob = spawner.mob();
    let meta = ItemMeta::new()
        .lore(
            values
                .lore
                .iter()
                .map(|line| Text::mini(&markup(line, &mob))),
        )
        // Vanilla's hint about spawn eggs: the item says itself what it spawns.
        .hide("minecraft:block_entity_data");
    let item = ItemStack::of("minecraft:spawner", count)?
        .with_name(&Text::mini(&markup(&values.name, &mob)))?
        .with(&meta)?;
    let data = spawner.to_bytes();
    let seal = key
        .seal(&data)
        .ok_or_else(|| Error::msg("the spawner could not be sealed"))?;
    item.put_data(DATA_KEY, data)?;
    item.put_data(SEAL_KEY, seal)?;
    Ok(item)
}

/// Reads a spawner item.
pub fn read(item: &ItemStack, key: Option<&Key>, accept_silkspawners: bool) -> Result<Read> {
    if let Some(data) = item.get_data::<Vec<u8>>(DATA_KEY)? {
        let seal = item.get_data::<Vec<u8>>(SEAL_KEY)?.unwrap_or_default();
        let sealed = key.is_some_and(|key| key.verify(&data, &seal));
        return Ok(match Spawner::from_bytes(&data) {
            Some(spawner) if sealed => Read::Spawner(spawner),
            _ => Read::Unverified,
        });
    }
    let Some(mob) = item.get_data::<String>(legacy::MOB_KEY)? else {
        return Ok(Read::Plain);
    };
    let settings = item.get_data::<String>(legacy::SETTINGS_KEY)?;
    Ok(match legacy::spawner(&mob, settings.as_deref()) {
        Some(spawner) if accept_silkspawners => Read::Spawner(spawner),
        _ => Read::Unverified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_mobs_are_left_to_the_client() {
        let zombie = Mob::parse("zombie").unwrap();
        assert_eq!(
            markup("<yellow>{entity} Spawner", &zombie),
            "<!italic><yellow><lang:entity.minecraft.zombie> Spawner"
        );
        assert_eq!(markup("{entity}", &Mob::empty()), "<!italic>Empty");
    }
}
