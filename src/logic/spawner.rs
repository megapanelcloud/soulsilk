//! What a spawner item carries: the data of the spawner block it came from.

use soulshale_plugin::nbt::{Compound, Nbt};

use super::mob::Mob;

/// Vanilla's settings of a new spawner. An item does not carry these values, so that a mined
/// spawner and a new one of the same mob stack.
const DEFAULTS: [(&str, i16); 6] = [
    ("MinSpawnDelay", 200),
    ("MaxSpawnDelay", 800),
    ("SpawnCount", 4),
    ("MaxNearbyEntities", 6),
    ("RequiredPlayerRange", 16),
    ("SpawnRange", 4),
];

/// Where the block is and the countdown to its next spawn, which belong to the block and not
/// to the item. `components` are those of the item the block was placed from.
const DROPPED: [&str; 7] = ["x", "y", "z", "id", "keepPacked", "components", "Delay"];

/// The data of a spawner, the same for the same spawner: its entries are sorted.
#[derive(Clone, Debug, PartialEq)]
pub struct Spawner(Compound);

impl Spawner {
    /// The data of a spawner block's NBT.
    pub fn from_block(mut tree: Compound) -> Spawner {
        for key in DROPPED {
            tree.remove(key);
        }
        for (key, value) in DEFAULTS {
            if tree.get(key).and_then(Nbt::as_i64) == Some(i64::from(value)) {
                tree.remove(key);
            }
        }
        let mut tree = sorted(&tree);
        if only_repeats_next(&tree) {
            tree.remove("SpawnPotentials");
        }
        Spawner(tree)
    }

    /// A spawner of a mob as Vanilla makes one.
    pub fn of(mob: &Mob) -> Spawner {
        let mut tree = Compound::new();
        if let Some(id) = mob.id() {
            let entity = Compound::new().with("id", id.as_str());
            let data = Compound::new().with("entity", Nbt::Compound(entity));
            tree.insert("SpawnData", Nbt::Compound(data));
        }
        Spawner(tree)
    }

    /// Reads what an item carries.
    pub fn from_bytes(bytes: &[u8]) -> Option<Spawner> {
        Compound::from_bytes(bytes).ok().map(Spawner::from_block)
    }

    /// What an item carries.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0.to_bytes()
    }

    /// The mob of the next spawn; empty for a spawner without one.
    pub fn mob(&self) -> Mob {
        self.0
            .get("SpawnData")
            .and_then(mob_of)
            .or_else(|| self.potentials().next())
            .unwrap_or_else(Mob::empty)
    }

    /// Every mob the spawner can spawn, the next one first. A spawner of a custom map can
    /// hold several, and a player needs the permission for each.
    pub fn mobs(&self) -> Vec<Mob> {
        let mut mobs = vec![self.mob()];
        for mob in self.potentials() {
            if !mobs.contains(&mob) {
                mobs.push(mob);
            }
        }
        mobs
    }

    fn potentials(&self) -> impl Iterator<Item = Mob> {
        self.0
            .get("SpawnPotentials")
            .and_then(Nbt::as_list)
            .unwrap_or_default()
            .iter()
            .filter_map(|potential| potential.as_compound()?.get("data"))
            .filter_map(mob_of)
    }

    /// The same spawner without any mob.
    #[must_use]
    pub fn without_mob(mut self) -> Spawner {
        self.0.remove("SpawnData");
        self.0.remove("SpawnPotentials");
        self
    }

    /// The NBT to merge into a newly placed spawner block. The countdown to the first spawn
    /// is drawn from the spawner's own delays with `roll`, so that breaking and placing a
    /// spawner again never makes it spawn sooner than it would have.
    pub fn placed(&self, roll: u32) -> Compound {
        let setting =
            |name: &str, default: i64| self.0.get(name).and_then(Nbt::as_i64).unwrap_or(default);
        let min = setting("MinSpawnDelay", 200).clamp(0, i64::from(i16::MAX));
        let max = setting("MaxSpawnDelay", 800).clamp(0, i64::from(i16::MAX));
        let delay = if max > min {
            min + i64::from(roll) % (max - min + 1)
        } else {
            min
        };
        let delay = i16::try_from(delay).unwrap_or(i16::MAX);
        let mut tree = self.0.clone();
        tree.insert("Delay", Nbt::Short(delay));
        tree
    }
}

/// Whether `SpawnPotentials` says nothing: it is empty, or holds only the next spawn, which is
/// how the game reads a spawner that names no potentials.
fn only_repeats_next(tree: &Compound) -> bool {
    let Some(potentials) = tree.get("SpawnPotentials").and_then(Nbt::as_list) else {
        return false;
    };
    match potentials {
        [] => true,
        [only] => only.as_compound().and_then(|p| p.get("data")) == tree.get("SpawnData"),
        _ => false,
    }
}

/// The mob of a `SpawnData` compound.
fn mob_of(data: &Nbt) -> Option<Mob> {
    let id = data
        .as_compound()?
        .get("entity")?
        .as_compound()?
        .get("id")?;
    Mob::parse(id.as_str()?)
}

fn sorted(tree: &Compound) -> Compound {
    let mut entries: Vec<(&str, &Nbt)> = tree.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    let mut out = Compound::new();
    for (name, value) in entries {
        out.insert(name, sorted_value(value));
    }
    out
}

fn sorted_value(value: &Nbt) -> Nbt {
    match value {
        Nbt::Compound(tree) => Nbt::Compound(sorted(tree)),
        Nbt::List(items) => Nbt::List(items.iter().map(sorted_value).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(id: &str) -> Nbt {
        let entity = Compound::new().with("id", id);
        Nbt::Compound(Compound::new().with("entity", Nbt::Compound(entity)))
    }

    fn block(extra: &[(&str, Nbt)]) -> Compound {
        let mut tree = Compound::new()
            .with("x", 3)
            .with("y", 64)
            .with("z", -7)
            .with("id", "minecraft:mob_spawner")
            .with("Delay", Nbt::Short(13));
        for (key, value) in DEFAULTS {
            tree.insert(key, Nbt::Short(value));
        }
        tree.insert("SpawnData", data("minecraft:zombie"));
        for (name, value) in extra {
            tree.insert(*name, value.clone());
        }
        tree
    }

    #[test]
    fn a_mined_vanilla_spawner_equals_a_given_one() {
        let zombie = Mob::parse("zombie").unwrap();
        let mined = Spawner::from_block(block(&[("SpawnPotentials", Nbt::List(Vec::new()))]));
        assert_eq!(mined, Spawner::of(&zombie));
        assert_eq!(mined.to_bytes(), Spawner::of(&zombie).to_bytes());
        assert_eq!(mined.mob(), zombie);
        assert_eq!(Spawner::of(&Mob::empty()).mob(), Mob::empty());
    }

    #[test]
    fn potentials_that_say_more_than_the_next_spawn_stay() {
        let potential =
            |id: &str| Nbt::Compound(Compound::new().with("weight", 1).with("data", data(id)));
        let repeated = block(&[(
            "SpawnPotentials",
            Nbt::List(vec![potential("minecraft:zombie")]),
        )]);
        let zombie = Mob::parse("zombie").unwrap();
        assert_eq!(Spawner::from_block(repeated), Spawner::of(&zombie));
        // A spawn egg just changed the next spawn: the pig comes once, then the zombie.
        let egged = Spawner::from_block(block(&[
            ("SpawnData", data("minecraft:pig")),
            (
                "SpawnPotentials",
                Nbt::List(vec![potential("minecraft:zombie")]),
            ),
        ]));
        assert_eq!(egged.mobs().len(), 2);
        assert!(egged.placed(0).get("SpawnPotentials").is_some());
    }

    #[test]
    fn every_value_of_a_custom_spawner_survives() {
        let tree = block(&[
            ("SpawnCount", Nbt::Short(9)),
            ("RequiredPlayerRange", Nbt::Short(64)),
            (
                "PublicBukkitValues",
                Nbt::Compound(Compound::new().with("a:b", 7)),
            ),
        ]);
        let spawner = Spawner::from_block(tree);
        let back = Spawner::from_bytes(&spawner.to_bytes()).unwrap();
        assert_eq!(back, spawner);
        let placed = back.placed(0);
        assert_eq!(placed.get("SpawnCount").and_then(Nbt::as_i64), Some(9));
        assert_eq!(
            placed.get("RequiredPlayerRange").and_then(Nbt::as_i64),
            Some(64)
        );
        assert!(placed.get("PublicBukkitValues").is_some());
        for dropped in ["x", "y", "z", "id"] {
            assert!(placed.get(dropped).is_none(), "{dropped}");
        }
    }

    #[test]
    fn the_order_of_entries_does_not_matter() {
        let one = Compound::new().with("SpawnCount", 1).with("SpawnRange", 2);
        let other = Compound::new().with("SpawnRange", 2).with("SpawnCount", 1);
        assert_eq!(
            Spawner::from_block(one).to_bytes(),
            Spawner::from_block(other).to_bytes()
        );
    }

    #[test]
    fn the_first_spawn_takes_as_long_as_any_other() {
        let delay = |spawner: &Spawner, roll| {
            spawner
                .placed(roll)
                .get("Delay")
                .and_then(Nbt::as_i64)
                .unwrap()
        };
        let vanilla = Spawner::of(&Mob::parse("pig").unwrap());
        for roll in [0, 1, 599, 600, 601, u32::MAX] {
            assert!((200..=800).contains(&delay(&vanilla, roll)), "{roll}");
        }
        assert_eq!(delay(&vanilla, 0), 200);
        assert_eq!(delay(&vanilla, 600), 800);
        let fixed = Spawner::from_block(block(&[
            ("MinSpawnDelay", Nbt::Short(50)),
            ("MaxSpawnDelay", Nbt::Short(10)),
        ]));
        assert_eq!(delay(&fixed, 12345), 50);
    }

    #[test]
    fn all_mobs_of_a_mixed_spawner_are_named() {
        let potential =
            |id: &str| Nbt::Compound(Compound::new().with("data", data(id)).with("weight", 1));
        let spawner = Spawner::from_block(block(&[(
            "SpawnPotentials",
            Nbt::List(vec![
                potential("minecraft:wither"),
                potential("minecraft:zombie"),
            ]),
        )]));
        let names: Vec<_> = spawner.mobs().iter().map(|m| m.name().to_owned()).collect();
        assert_eq!(names, ["zombie", "wither"]);
    }
}
