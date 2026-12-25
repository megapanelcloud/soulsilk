//! The name of the mob a spawner holds.

/// The name of a spawner without a mob.
pub const EMPTY: &str = "empty";

/// The type of the mob in a spawner: `zombie` for `minecraft:zombie`, `empty` for none.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Mob(String);

impl Mob {
    /// A spawner without a mob.
    pub fn empty() -> Mob {
        Mob(EMPTY.to_owned())
    }

    /// Reads `zombie`, `Zombie`, `minecraft:zombie` or `empty`; `None` for anything that can
    /// not be an entity type.
    pub fn parse(text: &str) -> Option<Mob> {
        let text = text.trim().to_ascii_lowercase();
        let text = text.strip_prefix("minecraft:").unwrap_or(&text);
        let part = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-./".contains(&b))
        };
        let mut parts = text.split(':');
        let valid = parts.next().is_some_and(part)
            && parts.next().is_none_or(part)
            && parts.next().is_none();
        (valid && text.len() <= 64).then(|| Mob(text.to_owned()))
    }

    /// Whether this is no mob.
    pub fn is_empty(&self) -> bool {
        self.0 == EMPTY
    }

    /// The name without `minecraft:`.
    pub fn name(&self) -> &str {
        &self.0
    }

    /// The entity type, `None` for no mob.
    pub fn id(&self) -> Option<String> {
        match () {
            () if self.is_empty() => None,
            () if self.0.contains(':') => Some(self.0.clone()),
            () => Some(format!("minecraft:{}", self.0)),
        }
    }

    /// The last part of a permission node about this mob.
    pub fn node(&self) -> String {
        self.0.replace([':', '/'], ".")
    }

    /// The English name: `Cave Spider`.
    pub fn title(&self) -> String {
        let path = self.0.rsplit(':').next().unwrap_or(&self.0);
        path.split('_')
            .map(|word| {
                let mut chars = word.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_ascii_uppercase().to_string() + chars.as_str()
                })
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The key the game's client translates into the name of the mob.
    pub fn translation_key(&self) -> String {
        match self.id() {
            Some(id) => format!("entity.{}", id.replace([':', '/'], ".")),
            None => "soulsilk.empty".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_read_in_every_form() {
        for text in ["zombie", " Zombie ", "minecraft:zombie", "MINECRAFT:ZOMBIE"] {
            assert_eq!(Mob::parse(text).unwrap().name(), "zombie", "{text}");
        }
        assert!(Mob::parse("empty").unwrap().is_empty());
        for text in ["", "a b", "zombie\"}", "a:b:c", "minecraft:", "{id:x}"] {
            assert_eq!(Mob::parse(text), None, "{text}");
        }
        assert_eq!(Mob::parse(&"a".repeat(65)), None);
    }

    #[test]
    fn names_turn_into_ids_nodes_and_titles() {
        let spider = Mob::parse("cave_spider").unwrap();
        assert_eq!(spider.id().as_deref(), Some("minecraft:cave_spider"));
        assert_eq!(spider.node(), "cave_spider");
        assert_eq!(spider.title(), "Cave Spider");
        assert_eq!(spider.translation_key(), "entity.minecraft.cave_spider");

        let modded = Mob::parse("pack:fire_ant").unwrap();
        assert_eq!(modded.id().as_deref(), Some("pack:fire_ant"));
        assert_eq!(modded.node(), "pack.fire_ant");
        assert_eq!(modded.title(), "Fire Ant");

        assert_eq!(Mob::empty().id(), None);
        assert_eq!(Mob::empty().translation_key(), "soulsilk.empty");
    }
}
