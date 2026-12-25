//! The placeholders `%soulsilk_...%`, for every plugin that uses the server's placeholder
//! service, such as soulshale-placeholders.

use std::sync::Arc;

use soulshale_plugin::Result;
use soulshale_plugin::Uuid;
use soulshale_plugin::services::{self, ServicePriority};

use crate::config::Values;
use crate::logic::mob::Mob;
use crate::permissions::{Action, may};
use crate::state::State;

/// Registers the namespace.
pub fn register(state: &Arc<State>) -> Result<()> {
    let state = Arc::clone(state);
    services::register_placeholders("soulsilk", ServicePriority::Normal, move |player, name| {
        value(&state, player, name)
    })
}

fn yes_no(yes: bool) -> String {
    if yes { "yes" } else { "no" }.to_owned()
}

/// The action and mob of `can_break_zombie`, and whether the config lets everyone do it.
fn can<'a>(values: &Values, name: &'a str) -> Option<(Action, &'a str, bool)> {
    let (action, mob) = name.strip_prefix("can_")?.split_once('_')?;
    Some(match action {
        "break" => (Action::Break, mob, values.disable_break),
        "place" => (Action::Place, mob, values.disable_place),
        "change" => (Action::Change, mob, values.disable_change),
        _ => return None,
    })
}

/// A value; `None` for a placeholder that does not exist. Without a player the text is empty.
fn value(state: &State, player: Option<Uuid>, name: &str) -> Option<String> {
    match name {
        "version" => Some(env!("CARGO_PKG_VERSION").to_owned()),
        "setup" => Some(yes_no(state.values().open())),
        "explosion" => Some(player.map_or(String::new(), |p| yes_no(state.explodes(p)))),
        _ => {
            let (action, mob, open) = can(&state.values(), name)?;
            let mob = Mob::parse(mob)?;
            Some(player.map_or(String::new(), |p| yes_no(open || may(p, action, &mob))))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_placeholders_are_split() {
        let values = Values {
            disable_place: true,
            ..Values::default()
        };
        assert_eq!(
            can(&values, "can_break_cave_spider"),
            Some((Action::Break, "cave_spider", false))
        );
        assert_eq!(
            can(&values, "can_place_pig"),
            Some((Action::Place, "pig", true))
        );
        assert_eq!(can(&values, "can_give_pig"), None);
        assert_eq!(can(&values, "version"), None);
    }
}
