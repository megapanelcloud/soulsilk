//! The name and lore of spawner items, and what counts when the server refuses them.

/// The name and lore of spawner items, in MiniMessage; `{entity}` is the mob.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// The name.
    pub name: String,
    /// The lines of the lore.
    pub lore: Vec<String>,
}

impl Default for Label {
    fn default() -> Label {
        Label {
            name: "<yellow>{entity} Spawner".to_owned(),
            lore: vec!["<gray>Mob: <white>{entity}".to_owned()],
        }
    }
}

impl Label {
    /// Builds with this label, or with the default one when that fails. The second value says
    /// why this one failed.
    pub fn build<T, E>(&self, build: impl Fn(&Label) -> Result<T, E>) -> (Result<T, E>, Option<E>) {
        match build(self) {
            Ok(built) => (Ok(built), None),
            Err(why) => (build(&Label::default()), Some(why)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(label: &Label) -> Result<String, &'static str> {
        if label.name.contains("show_item") {
            return Err("not a valid name");
        }
        Ok(label.name.clone())
    }

    #[test]
    fn an_unusable_label_gives_way_to_the_default() {
        let broken = Label {
            name: "<hover:show_item:foo:3>{entity}".to_owned(),
            ..Label::default()
        };
        let (built, why) = broken.build(server);
        assert_eq!(built, Ok(Label::default().name));
        assert_eq!(why, Some("not a valid name"));
    }

    #[test]
    fn a_usable_label_stays() {
        let own = Label {
            name: "{entity}".to_owned(),
            lore: Vec::new(),
        };
        assert_eq!(own.build(server), (Ok("{entity}".to_owned()), None));
    }
}
