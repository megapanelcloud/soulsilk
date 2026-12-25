//! `/soulsilk help`: the commands the sender may use; a click types one into the chat.

use soulshale_plugin::{ClickEvent, Component, HoverEvent, Invocation, Result, Sender, Text};

use crate::messages::{ACCENT, Arg, Msg, prefixed};
use crate::permissions::{self as node, has};
use crate::state::State;

/// A command, what is typed on a click, its description and its permission.
const COMMANDS: [(&str, &str, Msg, &str); 6] = [
    (
        "/soulsilk give <players> <mob> [amount]",
        "/soulsilk give ",
        Msg::HelpGive,
        node::GIVE,
    ),
    (
        "/soulsilk set <mob>",
        "/soulsilk set ",
        Msg::HelpSet,
        node::SET,
    ),
    (
        "/soulsilk entities",
        "/soulsilk entities",
        Msg::HelpEntities,
        node::ENTITIES,
    ),
    (
        "/soulsilk explosion <enable|disable|setting> <player>",
        "/soulsilk explosion ",
        Msg::HelpExplosion,
        node::EXPLOSION_COMMAND,
    ),
    (
        "/soulsilk setup",
        "/soulsilk setup",
        Msg::HelpSetup,
        node::SETUP,
    ),
    (
        "/soulsilk reload",
        "/soulsilk reload",
        Msg::HelpReload,
        node::RELOAD,
    ),
];

impl State {
    pub(super) fn help(&self, inv: &Invocation<'_>) -> Result<i32> {
        let version = [Arg::Text(env!("CARGO_PKG_VERSION"))];
        let Sender::Player(player) = inv.sender() else {
            let mut lines = vec![Msg::Version.english(&version)];
            for (usage, _, about, _) in COMMANDS {
                lines.push(format!("{usage}: {}", about.english(&[])));
            }
            inv.reply(&Text::plain(lines.join("\n")))?;
            return Ok(1);
        };
        let title = Msg::HelpTitle.component(&version);
        inv.reply(&prefixed(title).into())?;
        let mine = Component::text("  ").append(Msg::HelpMine.component(&[]));
        inv.reply(&mine.into())?;
        for (usage, typed, about, _) in COMMANDS.into_iter().filter(|c| has(player, c.3)) {
            let line = Component::text("  ")
                .append(Component::text(usage).color(ACCENT))
                .append(Component::text("  "))
                .append(about.component(&[]))
                .click(ClickEvent::SuggestCommand(typed.to_owned()))
                .hover(HoverEvent::text(Msg::HelpClick.component(&[])));
            inv.reply(&line.into())?;
        }
        Ok(1)
    }
}
