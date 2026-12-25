//! The permission nodes.

use soulshale_plugin::slots::Permission;
use soulshale_plugin::{Player, Uuid};

use crate::logic::mob::Mob;

/// Sets off the explosions of the config.
pub const EXPLOSION: &str = "soulsilk.explosion";
/// `/soulsilk give`.
pub const GIVE: &str = "soulsilk.command.give";
/// `/soulsilk set`.
pub const SET: &str = "soulsilk.command.set";
/// `/soulsilk explosion`.
pub const EXPLOSION_COMMAND: &str = "soulsilk.command.explosion";
/// `/soulsilk setup`.
pub const SETUP: &str = "soulsilk.command.setup";
/// `/soulsilk reload`.
pub const RELOAD: &str = "soulsilk.command.reload";
/// `/soulsilk entities`.
pub const ENTITIES: &str = "soulsilk.command.entities";
/// `/soulsilk version`.
pub const VERSION: &str = "soulsilk.command.version";

/// What a player does with spawners of a mob: each has a node per mob and one for all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Gets mined spawners.
    Break,
    /// Places spawner items.
    Place,
    /// Changes spawners with spawn eggs.
    Change,
    /// Gives spawners with the command.
    Give,
    /// Changes spawners with the command.
    Set,
}

impl Action {
    /// Every action.
    pub const ALL: [Action; 5] = [
        Action::Break,
        Action::Place,
        Action::Change,
        Action::Give,
        Action::Set,
    ];

    const fn prefix(self) -> &'static str {
        match self {
            Action::Break => "soulsilk.break",
            Action::Place => "soulsilk.place",
            Action::Change => "soulsilk.change",
            Action::Give => GIVE,
            Action::Set => SET,
        }
    }

    /// The node for every mob.
    pub fn all(self) -> String {
        format!("{}.*", self.prefix())
    }

    /// The node of one mob.
    pub fn node(self, mob: &Mob) -> String {
        format!("{}.{}", self.prefix(), mob.node())
    }
}

/// Whether a player has a node; `false` when the server cannot say.
pub fn has(player: Uuid, node: &str) -> bool {
    Player::new(player).has_permission(node).unwrap_or(false)
}

/// Whether a player may do something with spawners of a mob. A node of the mob that somebody
/// set on purpose wins over the node for all, so single mobs can be left out.
pub fn may(player: Uuid, action: Action, mob: &Mob) -> bool {
    match Player::new(player).permission_state(&action.node(mob)) {
        Ok(Permission::Allow) => true,
        Ok(Permission::Undefined) => has(player, &action.all()),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_name_the_mob() {
        let mob = Mob::parse("cave_spider").unwrap();
        assert_eq!(Action::Break.node(&mob), "soulsilk.break.cave_spider");
        assert_eq!(Action::Give.all(), "soulsilk.command.give.*");
        assert_eq!(Action::Place.node(&Mob::empty()), "soulsilk.place.empty");
    }
}
