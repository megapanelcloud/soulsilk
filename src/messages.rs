//! What players read, translated by the server for each player's client.

use soulshale_plugin::{Color, Component, TextColor};

use crate::logic::mob::Mob;

macro_rules! messages {
    ($($(#[$doc:meta])* $name:ident = $key:literal, $color:ident, $english:literal;)*) => {
        /// A message of the plugin.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Msg {
            $($(#[$doc])* $name,)*
        }

        impl Msg {
            /// Every message.
            pub const ALL: [Msg; [$($key),*].len()] = [$(Msg::$name),*];

            /// Its key in the language files, without the plugin's prefix.
            pub const fn key(self) -> &'static str {
                match self { $(Msg::$name => $key,)* }
            }

            const fn color(self) -> Color {
                match self { $(Msg::$name => $color,)* }
            }

            /// Its English text, as in `lang/en_us.json`.
            const fn template(self) -> &'static str {
                match self { $(Msg::$name => $english,)* }
            }
        }
    };
}

const ERROR: Color = Color::rgb(0xff_55_55);
const SUCCESS: Color = Color::rgb(0x55_ff_55);
const WARNING: Color = Color::rgb(0xff_aa_00);
const INFO: Color = Color::rgb(0xaa_aa_aa);
/// Mobs, names and numbers inside a line.
pub const VALUE: Color = Color::rgb(0xff_ff_ff);
/// The plugin's name and its commands.
pub const ACCENT: Color = Color::rgb(0x55_ff_ff);

messages! {
    /// The name of no mob.
    Empty = "empty", INFO, "empty";
    /// A break refused for lack of permission.
    DenyBreak = "deny_break", ERROR, "You may not take %s spawners.";
    /// A break refused for the tool.
    DenyTool = "deny_tool", ERROR, "Only a pickaxe with Silk Touch breaks spawners.";
    /// A break starts that destroys the spawner for lack of permission.
    WarnPermission = "warn_permission", WARNING, "Careful: you may not take %s spawners. Mining destroys it.";
    /// A break starts that destroys the spawner because of the tool.
    WarnTool = "warn_tool", WARNING, "Careful: only a pickaxe with Silk Touch keeps this spawner.";
    /// The drop chance failed.
    Unlucky = "unlucky", WARNING, "The spawner shattered.";
    /// A placement refused.
    DenyPlace = "deny_place", ERROR, "You may not place %s spawners.";
    /// A change refused.
    DenyChange = "deny_change", ERROR, "You may not turn spawners into %s spawners.";
    /// An item without a valid seal.
    Unverified = "unverified", ERROR, "This spawner item is not from this server and cannot be placed.";
    /// The server could not write the block, or the key is missing.
    Unavailable = "unavailable", ERROR, "Spawners cannot be handled right now. Please tell an admin.";
    /// The sender of `give`.
    Given = "given", SUCCESS, "Gave %s %s spawners to %s.";
    /// The sender of `give` for one spawner.
    GivenOne = "given_one", SUCCESS, "Gave %s %s spawner to %s.";
    /// `give` to oneself.
    GivenSelf = "given_self", SUCCESS, "You received %s %s spawners.";
    /// `give` of one spawner to oneself.
    GivenSelfOne = "given_self_one", SUCCESS, "You received %s %s spawner.";
    /// The receiver of `give`.
    Received = "received", SUCCESS, "You received %s %s spawners from %s.";
    /// The receiver of `give` of one spawner.
    ReceivedOne = "received_one", SUCCESS, "You received %s %s spawner from %s.";
    /// `set` worked.
    SetDone = "set_done", SUCCESS, "This spawner now spawns: %s.";
    /// `set` to what it is already.
    SetUnchanged = "set_unchanged", INFO, "This spawner already spawns: %s.";
    /// `set` without a spawner.
    NoTarget = "no_target", ERROR, "Look at a spawner first.";
    /// `set` where another plugin protects.
    Protected = "protected", ERROR, "This spawner is protected.";
    /// An unknown mob.
    UnknownMob = "unknown_mob", ERROR, "There is no mob called %s. See /soulsilk entities.";
    /// The per-mob permission of a command.
    DenyCommandMob = "deny_command_mob", ERROR, "You may not use %s with this command.";
    /// The console tried `set`.
    PlayersOnly = "players_only", ERROR, "Only players can do that.";
    /// Nobody to act on.
    NoPlayer = "no_player", ERROR, "That player is not online.";
    /// Explosions switched on.
    ExplosionEnabled = "explosion_enabled", SUCCESS, "Spawner explosions are now on for %s until they leave.";
    /// Explosions switched off.
    ExplosionDisabled = "explosion_disabled", SUCCESS, "Spawner explosions are now off for %s until they leave.";
    /// Explosions are on.
    ExplosionOn = "explosion_on", INFO, "Spawner explosions are on for %s.";
    /// Explosions are off.
    ExplosionOff = "explosion_off", INFO, "Spawner explosions are off for %s.";
    /// Before `setup` does anything.
    SetupWarning = "setup_warning", WARNING, "Setup lets every player mine, place and change spawners of every mob. That allows mob farms.";
    /// The click that confirms `setup`.
    SetupConfirm = "setup_confirm", ACCENT, "[Click to confirm]";
    /// `setup confirm` done.
    SetupDone = "setup_done", SUCCESS, "Every player can now mine, place and change spawners. Undo: /soulsilk setup revert";
    /// `setup revert` done.
    SetupReverted = "setup_reverted", SUCCESS, "Spawners need permissions again.";
    /// The config could not be written.
    SaveFailed = "save_failed", ERROR, "config.toml could not be written: %s";
    /// The config was read again.
    Reloaded = "reloaded", SUCCESS, "Read config.toml again.";
    /// The config was read, but the item text in it cannot be used.
    ReloadedBadText = "reloaded_bad_text", WARNING, "Read config.toml again. item.name or item.lore cannot be used, the default text counts. See the server log.";
    /// The config could not be read.
    ReloadFailed = "reload_failed", ERROR, "The configuration was not reloaded: %s";
    /// The list of mobs.
    Entities = "entities", INFO, "Mobs: %s";
    /// `version`.
    Version = "version", INFO, "SoulSilk %s";
    /// The first line of the help.
    HelpTitle = "help_title", INFO, "Version %s. Click a command to type it.";
    /// The help: how to mine.
    HelpMine = "help_mine", INFO, "Take a spawner along: mine it with a Silk Touch pickaxe.";
    /// The help of `give`.
    HelpGive = "help_give", INFO, "gives spawners";
    /// The help of `set`.
    HelpSet = "help_set", INFO, "changes the spawner you look at";
    /// The help of `entities`.
    HelpEntities = "help_entities", INFO, "lists the mobs";
    /// The help of `explosion`.
    HelpExplosion = "help_explosion", INFO, "explosions of a player";
    /// The help of `setup`.
    HelpSetup = "help_setup", INFO, "opens spawners to every player";
    /// The help of `reload`.
    HelpReload = "help_reload", INFO, "reads config.toml again";
    /// Shown over a command of the help.
    HelpClick = "help_click", INFO, "Click to type this command";
}

/// A value inside a message.
#[derive(Clone, Copy, Debug)]
pub enum Arg<'a> {
    /// A name or a number.
    Text(&'a str),
    /// A mob, shown in the reader's language.
    Mob(&'a Mob),
}

impl Arg<'_> {
    fn component(self) -> Component {
        match self {
            Arg::Text(text) => Component::text(text),
            Arg::Mob(mob) => Component::translatable(mob.translation_key()),
        }
    }

    fn english(self) -> String {
        match self {
            Arg::Text(text) => text.to_owned(),
            Arg::Mob(mob) if mob.is_empty() => Msg::Empty.template().to_owned(),
            Arg::Mob(mob) => mob.title(),
        }
    }
}

/// A chat line behind the plugin's name.
pub fn prefixed(line: Component) -> Component {
    Component::empty()
        .append(Component::text("SoulSilk").color(ACCENT))
        .append(Component::text(" \u{bb} ").color(TextColor::DARK_GRAY))
        .append(line)
}

impl Msg {
    /// The translated line; its values stand out.
    pub fn component(self, args: &[Arg<'_>]) -> Component {
        Component::translatable(format!("soulsilk.{}", self.key()))
            .args(args.iter().map(|a| a.component().color(VALUE)))
            .color(self.color())
    }

    /// The English text, for the console: it has no language of its own.
    pub fn english(self, args: &[Arg<'_>]) -> String {
        let mut parts = self.template().split("%s");
        let mut out = parts.next().unwrap_or_default().to_owned();
        for (i, part) in parts.enumerate() {
            out.push_str(&args.get(i).map(|a| a.english()).unwrap_or_default());
            out.push_str(part);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_console_reads_english() {
        let mob = Mob::parse("cave_spider").unwrap();
        assert_eq!(
            Msg::Given.english(&[Arg::Text("2"), Arg::Mob(&mob), Arg::Text("Alex")]),
            "Gave 2 Cave Spider spawners to Alex."
        );
        assert_eq!(
            Msg::SetDone.english(&[Arg::Mob(&Mob::empty())]),
            "This spawner now spawns: empty."
        );
    }

    #[test]
    fn every_language_file_has_every_message() {
        let english = std::fs::read_to_string("lang/en_us.json").unwrap();
        for msg in Msg::ALL {
            let line = format!("\"soulsilk.{}\": {:?}", msg.key(), msg.template());
            assert!(english.contains(&line), "{line} is not in lang/en_us.json");
        }
        for file in std::fs::read_dir("lang").unwrap() {
            let path = file.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(
                text.matches("\"soulsilk.").count(),
                Msg::ALL.len(),
                "{path:?}"
            );
            for msg in Msg::ALL {
                let key = format!("\"soulsilk.{}\":", msg.key());
                let line = text.lines().find(|l| l.contains(&key));
                let line = line.unwrap_or_else(|| panic!("{key} is missing in {path:?}"));
                let holes = |l: &str| l.matches("%s").count();
                assert_eq!(holes(line), holes(msg.template()), "{key} of {path:?}");
            }
        }
    }
}
