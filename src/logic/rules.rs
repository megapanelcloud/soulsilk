//! What happens to a spawner a player breaks.

use soulshale_plugin::nbt::{Compound, Nbt};

/// The level of Silk Touch of an item's NBT, 0 without it.
pub fn silk_touch(item: &Compound) -> u32 {
    let enchantments = item
        .get("components")
        .and_then(Nbt::as_compound)
        .and_then(|c| c.get("minecraft:enchantments"))
        .and_then(Nbt::as_compound);
    // Older versions of the game keep the levels one deeper.
    let levels = enchantments.map(|e| e.get("levels").and_then(Nbt::as_compound).unwrap_or(e));
    levels
        .and_then(|l| l.get("minecraft:silk_touch"))
        .and_then(Nbt::as_i64)
        .and_then(|level| u32::try_from(level).ok())
        .unwrap_or(0)
}

/// The settings of breaking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreakRules {
    /// The chance in percent that a mined spawner drops.
    pub drop_chance: f64,
    /// Whether players who get nothing may still break spawners.
    pub destroyable: bool,
    /// Whether only pickaxes mine spawners.
    pub pickaxe_required: bool,
    /// Whether the tool needs Silk Touch.
    pub silk_touch_required: bool,
    /// The lowest level of Silk Touch that counts.
    pub silk_touch_level: u32,
}

impl Default for BreakRules {
    fn default() -> BreakRules {
        BreakRules {
            drop_chance: 100.0,
            destroyable: true,
            pickaxe_required: true,
            silk_touch_required: true,
            silk_touch_level: 1,
        }
    }
}

/// What a player mines with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tool {
    /// Whether it is a pickaxe.
    pub pickaxe: bool,
    /// Its level of Silk Touch, 0 without it.
    pub silk_touch: u32,
}

/// Why a break would lose the spawner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    /// The player may not take it.
    Permission,
    /// The tool cannot take it.
    Tool,
}

/// The end of a break.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The spawner drops as an item.
    Keep,
    /// The spawner is destroyed.
    Destroy {
        /// The player could have kept it but was unlucky with the drop chance.
        unlucky: bool,
    },
    /// The break is refused: the player may not take the spawner.
    DenyPermission,
    /// The break is refused: the tool cannot take the spawner.
    DenyTool,
}

impl BreakRules {
    /// Whether a tool can take spawners.
    pub fn takes(&self, tool: Tool) -> bool {
        (tool.pickaxe || !self.pickaxe_required)
            && (tool.silk_touch >= self.silk_touch_level || !self.silk_touch_required)
    }

    /// Why a player would destroy a spawner by breaking it, to warn before it happens. `None`
    /// when they get it, or when the break is refused anyway.
    pub fn loss(&self, permitted: bool, tool: Tool) -> Option<Loss> {
        match () {
            () if !self.destroyable => None,
            () if !permitted => Some(Loss::Permission),
            () if !self.takes(tool) => Some(Loss::Tool),
            () => None,
        }
    }

    /// What happens when a player, who has the permission or not, breaks a spawner; `roll`
    /// is a number from 0 up to 100.
    pub fn decide(&self, permitted: bool, tool: Tool, roll: f64) -> Outcome {
        if permitted && self.takes(tool) {
            return if roll < self.drop_chance {
                Outcome::Keep
            } else {
                Outcome::Destroy { unlucky: true }
            };
        }
        match () {
            () if self.destroyable => Outcome::Destroy { unlucky: false },
            () if !permitted => Outcome::DenyPermission,
            () => Outcome::DenyTool,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SILK: Tool = Tool {
        pickaxe: true,
        silk_touch: 1,
    };
    const DESTROY: Outcome = Outcome::Destroy { unlucky: false };

    #[test]
    fn silk_touch_is_read_from_the_item() {
        let item = |enchantments: Compound| {
            let components =
                Compound::new().with("minecraft:enchantments", Nbt::Compound(enchantments));
            Compound::new().with("components", Nbt::Compound(components))
        };
        let silk = Compound::new().with("minecraft:silk_touch", 2);
        assert_eq!(silk_touch(&item(silk.clone())), 2);
        let old = Compound::new().with("levels", Nbt::Compound(silk));
        assert_eq!(silk_touch(&item(old)), 2);
        assert_eq!(silk_touch(&item(Compound::new())), 0);
        assert_eq!(silk_touch(&Compound::new()), 0);
    }

    #[test]
    fn silk_touch_pickaxes_keep_spawners() {
        let rules = BreakRules::default();
        assert_eq!(rules.decide(true, SILK, 99.9), Outcome::Keep);
        assert_eq!(rules.decide(false, SILK, 0.0), DESTROY);
        let plain = Tool {
            pickaxe: true,
            silk_touch: 0,
        };
        assert_eq!(rules.decide(true, plain, 0.0), DESTROY);
        let shovel = Tool {
            pickaxe: false,
            silk_touch: 1,
        };
        assert_eq!(rules.decide(true, shovel, 0.0), DESTROY);
    }

    #[test]
    fn spawners_can_be_made_unbreakable_for_others() {
        let rules = BreakRules {
            destroyable: false,
            ..BreakRules::default()
        };
        assert_eq!(rules.decide(false, SILK, 0.0), Outcome::DenyPermission);
        assert_eq!(rules.decide(true, Tool::default(), 0.0), Outcome::DenyTool);
        assert_eq!(rules.decide(true, SILK, 0.0), Outcome::Keep);
    }

    #[test]
    fn an_unlucky_roll_destroys_and_cannot_be_retried() {
        let rules = BreakRules {
            drop_chance: 25.0,
            destroyable: false,
            ..BreakRules::default()
        };
        assert_eq!(rules.decide(true, SILK, 24.9), Outcome::Keep);
        let unlucky = Outcome::Destroy { unlucky: true };
        assert_eq!(rules.decide(true, SILK, 25.0), unlucky);
        let never = BreakRules {
            drop_chance: 0.0,
            ..rules
        };
        assert_eq!(never.decide(true, SILK, 0.0), unlucky);
    }

    #[test]
    fn requirements_can_be_turned_off() {
        let rules = BreakRules {
            pickaxe_required: false,
            silk_touch_required: false,
            ..BreakRules::default()
        };
        assert!(rules.takes(Tool::default()));
        let strict = BreakRules {
            silk_touch_level: 2,
            ..BreakRules::default()
        };
        assert!(!strict.takes(SILK));
    }

    #[test]
    fn players_who_would_destroy_a_spawner_are_warned() {
        let rules = BreakRules::default();
        let silk = Tool {
            pickaxe: true,
            silk_touch: 1,
        };
        assert_eq!(rules.loss(true, silk), None);
        assert_eq!(rules.loss(false, silk), Some(Loss::Permission));
        assert_eq!(rules.loss(true, Tool::default()), Some(Loss::Tool));
        let kept = BreakRules {
            destroyable: false,
            ..rules
        };
        assert_eq!(kept.loss(false, Tool::default()), None);
    }
}
