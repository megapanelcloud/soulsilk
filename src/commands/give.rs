//! `/soulsilk give <players> <mob> [amount]`.

use soulshale_plugin::{Ctx, Invocation, Player, Result, Sender, Uuid};

use super::{refuse, reply, visible};
use crate::feedback::TAKEN;
use crate::items;
use crate::logic::spawner::Spawner;
use crate::messages::{Arg, Msg};
use crate::permissions::{Action, may};
use crate::state::State;

/// The most spawners in one stack.
const STACK: u32 = 64;

impl State {
    pub(super) fn give(&self, ctx: &Ctx<'_>, inv: &Invocation<'_>) -> Result<i32> {
        let Some(game) = self.game() else {
            return Ok(0);
        };
        let typed = inv.string("mob").unwrap_or_default();
        let Some(mob) = game.mob(typed) else {
            return refuse(inv, Msg::UnknownMob, &[Arg::Text(typed)]);
        };
        let sender = match inv.sender() {
            Sender::Player(uuid) => Some(uuid),
            _ => None,
        };
        if sender.is_some_and(|player| !may(player, Action::Give, &mob)) {
            return refuse(inv, Msg::DenyCommandMob, &[Arg::Mob(&mob)]);
        }
        let Some(key) = &self.seal else {
            return refuse(inv, Msg::Unavailable, &[]);
        };
        let targets = visible(inv, inv.players("targets"))?;
        if targets.is_empty() {
            return refuse(inv, Msg::NoPlayer, &[]);
        }
        let amount = inv.int("amount").and_then(|a| u32::try_from(a).ok());
        let amount = amount.unwrap_or(1).max(1);
        let values = self.values();
        let spawner = Spawner::of(&mob);
        let count = amount.to_string();
        let args = [Arg::Text(&count), Arg::Mob(&mob)];
        for &target in &targets {
            let mut left = amount;
            while left > 0 {
                let stack = left.min(STACK);
                ctx.player(target)
                    .give(&items::build(&values, key, &spawner, stack)?)?;
                left -= stack;
            }
            self.play(target, TAKEN);
            self.announce_gift(inv, sender, target, &args)?;
        }
        Ok(i32::try_from(targets.len()).unwrap_or(i32::MAX))
    }

    /// Tells both sides who gave what to whom.
    fn announce_gift(
        &self,
        inv: &Invocation<'_>,
        sender: Option<Uuid>,
        target: Uuid,
        args: &[Arg<'_>; 2],
    ) -> Result<()> {
        let [count, mob] = *args;
        let one = matches!(count, Arg::Text("1"));
        if sender.is_some_and(|uuid| uuid.to_u128() == target.to_u128()) {
            let msg = if one {
                Msg::GivenSelfOne
            } else {
                Msg::GivenSelf
            };
            reply(inv, msg, &[count, mob])?;
            return Ok(());
        }
        let name = Player::new(target).name()?;
        let (given, received) = if one {
            (Msg::GivenOne, Msg::ReceivedOne)
        } else {
            (Msg::Given, Msg::Received)
        };
        reply(inv, given, &[count, mob, Arg::Text(&name)])?;
        // A sender hidden from the receiver stays unnamed.
        let from = match sender {
            Some(uuid) if Player::new(target).can_see(uuid)? => Player::new(uuid).name()?,
            _ => "Server".to_owned(),
        };
        Self::tell(target, received, &[count, mob, Arg::Text(&from)]);
        Ok(())
    }
}
