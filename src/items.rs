//! Spawner items: built from the data of a spawner, and read back when they are placed.

use soulshale_plugin::{DataHolder, Error, ItemMeta, ItemStack, Result, Text, error};

use crate::config::Values;
use crate::logic::label::Label;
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

/// A stack with the name and lore, without a spawner yet.
fn labelled(label: &Label, mob: &Mob, count: u32) -> Result<ItemStack> {
    let meta = ItemMeta::new()
        .lore(label.lore.iter().map(|line| Text::mini(&markup(line, mob))))
        // Vanilla's hint about spawn eggs: the item says itself what it spawns.
        .hide("minecraft:block_entity_data");
    ItemStack::of("minecraft:spawner", count)?
        .with_name(&Text::mini(&markup(&label.name, mob)))?
        .with(&meta)
}

/// Why the server refuses items with this label; `None` when it takes them.
pub fn unusable(label: &Label) -> Option<Error> {
    [
        Mob::parse("zombie").unwrap_or_else(Mob::empty),
        Mob::empty(),
    ]
    .iter()
    .find_map(|mob| labelled(label, mob, 1).err())
}

/// Says in the log that the configured name or lore is left out.
pub fn report_unusable(why: &Error) {
    error!("config.toml: item.name or item.lore cannot be used, the default text counts: {why}");
}

/// A stack of spawner items. A label the server refuses gives way to the default one, so that
/// a mistake in the config never costs a spawner.
pub fn build(values: &Values, key: &Key, spawner: &Spawner, count: u32) -> Result<ItemStack> {
    let mob = spawner.mob();
    let (item, why) = values.label.build(|label| labelled(label, &mob, count));
    if let Some(why) = why {
        report_unusable(&why);
    }
    let item = item?;
    let data = spawner.to_bytes();
    let seal = key
        .seal(&data)
        .ok_or_else(|| Error::msg("the spawner could not be sealed"))?;
    item.put_data(DATA_KEY, data)?;
    item.put_data(SEAL_KEY, seal)?;
    Ok(item)
}

/// Reads a spawner item. An unsealed one of SilkSpawners counts only if it is accepted and
/// the server knows its mob.
pub fn read(
    item: &ItemStack,
    key: Option<&Key>,
    accept_silkspawners: bool,
    known: impl Fn(&Mob) -> bool,
) -> Result<Read> {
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
        Some(spawner) if accept_silkspawners && spawner.mobs().iter().all(known) => {
            Read::Spawner(spawner)
        }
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
