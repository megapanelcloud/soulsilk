//! `/soulsilk`, and `/silkspawners` for those who know the Bukkit plugin.

mod explosion;
mod give;
mod help;
mod set;
mod setup;

use soulshale_plugin::{
    ArgType, Command, Concurrent, Invocation, Load, Player, Result, Sender, Text, Uuid,
};

use crate::SoulSilk;
use crate::messages::{Arg, Msg, prefixed};
use crate::permissions as node;
use crate::state::State;

type Tree = Command<SoulSilk, Concurrent>;

/// The most spawners one `give` hands out: a full inventory of stacks.
const MAX_GIVE: i32 = 36 * 64;

/// Registers the commands.
pub fn register(load: &mut Load<SoulSilk, Concurrent>) -> Result<()> {
    load.command(tree("soulsilk"))?;
    load.command(tree("silkspawners"))
}

/// An argument for a mob, with the mobs of the server as suggestions.
fn mob_argument() -> Tree {
    Command::argument("mob", ArgType::Word).suggests(|p: &SoulSilk, _, _| {
        Ok(p.0
            .game()
            .map(|game| game.mob_names().map(str::to_owned).collect())
            .unwrap_or_default())
    })
}

fn give() -> Tree {
    let amount = Command::argument(
        "amount",
        ArgType::Integer {
            min: Some(1),
            max: Some(MAX_GIVE),
        },
    )
    .executes(|p: &SoulSilk, ctx, inv| p.0.give(ctx, inv));
    let mob = mob_argument()
        .executes(|p: &SoulSilk, ctx, inv| p.0.give(ctx, inv))
        .then(amount);
    Command::literal("give")
        .requires(node::GIVE)
        .then(Command::argument("targets", ArgType::Players).then(mob))
}

fn explosion() -> Tree {
    let mut tree = Command::literal("explosion").requires(node::EXPLOSION_COMMAND);
    for (name, on) in [
        ("enable", Some(true)),
        ("disable", Some(false)),
        ("setting", None),
    ] {
        tree = tree.then(
            Command::literal(name).then(
                Command::argument("player", ArgType::Player)
                    .executes(move |p: &SoulSilk, _, inv| p.0.explosion_command(inv, on)),
            ),
        );
    }
    tree
}

fn setup() -> Tree {
    Command::literal("setup")
        .requires(node::SETUP)
        .executes(|p: &SoulSilk, _, inv| p.0.setup_warning(inv))
        .then(
            Command::literal("confirm")
                .executes(|p: &SoulSilk, _, inv| setup::setup(&p.0, inv, true)),
        )
        .then(
            Command::literal("revert")
                .executes(|p: &SoulSilk, _, inv| setup::setup(&p.0, inv, false)),
        )
}

fn tree(name: &str) -> Tree {
    Command::literal(name)
        .executes(|p: &SoulSilk, _, inv| p.0.help(inv))
        .then(Command::literal("help").executes(|p: &SoulSilk, _, inv| p.0.help(inv)))
        .then(give())
        .then(
            Command::literal("set")
                .requires(node::SET)
                .then(mob_argument().executes(|p: &SoulSilk, ctx, inv| p.0.set(ctx, inv))),
        )
        .then(
            Command::literal("entities")
                .requires(node::ENTITIES)
                .executes(|p: &SoulSilk, _, inv| p.0.entities(inv)),
        )
        .then(explosion())
        .then(setup())
        .then(
            Command::literal("reload")
                .requires(node::RELOAD)
                .executes(|p: &SoulSilk, _, inv| p.0.reload_command(inv)),
        )
        .then(
            Command::literal("version")
                .requires(node::VERSION)
                .executes(|_: &SoulSilk, _, inv| {
                    reply(inv, Msg::Version, &[Arg::Text(env!("CARGO_PKG_VERSION"))])
                }),
        )
}

/// Replies with a message; consoles read English. The result is the command's value: 1 for
/// done, 0 for refused.
fn reply(inv: &Invocation<'_>, msg: Msg, args: &[Arg<'_>]) -> Result<i32> {
    let text: Text = match inv.sender() {
        Sender::Player(_) => prefixed(msg.component(args)).into(),
        _ => Text::plain(msg.english(args)),
    };
    inv.reply(&text)?;
    Ok(1)
}

/// [`reply`] for a refusal.
fn refuse(inv: &Invocation<'_>, msg: Msg, args: &[Arg<'_>]) -> Result<i32> {
    reply(inv, msg, args)?;
    Ok(0)
}

/// The players a command named, without those the sender must not know about.
fn visible(inv: &Invocation<'_>, mut players: Vec<Uuid>) -> Result<Vec<Uuid>> {
    if let Sender::Player(sender) = inv.sender() {
        let hidden = Player::new(sender).hidden()?;
        players.retain(|player| hidden.iter().all(|h| h.to_u128() != player.to_u128()));
    }
    Ok(players)
}

impl State {
    fn entities(&self, inv: &Invocation<'_>) -> Result<i32> {
        let names = self
            .game()
            .map(|game| game.mob_names().collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        reply(inv, Msg::Entities, &[Arg::Text(&names)])
    }

    fn reload_command(&self, inv: &Invocation<'_>) -> Result<i32> {
        match self.reload() {
            Ok(true) => reply(inv, Msg::Reloaded, &[]),
            Ok(false) => reply(inv, Msg::ReloadedBadText, &[]),
            Err(e) => {
                let why = e.message().unwrap_or("?").to_owned();
                refuse(inv, Msg::ReloadFailed, &[Arg::Text(&why)])
            }
        }
    }
}
