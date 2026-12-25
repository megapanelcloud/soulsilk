<p align="center"><img src="docs/images/icon.png" alt="MegaPanel" width="128"></p>

# SoulSilk

Mine monster spawners with Silk Touch and place them somewhere else, on
[Soulshale](https://github.com/hthoene/soulshale) servers. SoulSilk is a native port of the Bukkit plugin
[SilkSpawners](https://github.com/CorneliusMa/SilkSpawners_v2) by Cornelius May and contributors.

![A player with a pickaxe in front of a spawner in a mossy dungeon](docs/images/dungeon.png)

*A Silk Touch pickaxe is all it takes.*

> [!TIP]
> **Need a Minecraft server?** Host your Soulshale server at [MegaPanel](https://megapanel.cloud/): free Soulshale package, plugins, console and backups in one panel.

- **The whole spawner moves.** Mob, spawn count, range, delays, weighted mobs of custom maps: every setting
  of the spawner is kept.
- **One spawner stays one spawner.** A mined spawner drops one item and no experience, also when two players
  dig at it, the inventory is full, or a protection plugin refuses the break.
- **Items cannot be faked.** Spawner items are sealed by the server. Renaming them or writing item data does
  not change the mob.
- **Permissions per mob**, for mining, placing and spawn eggs.
- **Commands** to hand out spawners and to change the mob of one.
- **Optional explosions** when a spawner is broken.
- **English and German**, chosen by each player's client. Mob names follow the client's language.

## Install

1. Put `soulsilk-<version>.soul` into the server's `plugins` folder.
2. Restart the server. `plugins/soulsilk/config.toml` appears with every setting explained.

Needs Soulshale 0.1.0-beta.39 (Minecraft 26.4.1) or later, and on Linux glibc 2.28 or later. A package holds
the library for the platforms it was built on; [build it yourself](docs/DEVELOPMENT.md) for others. Optional:
[soulshale-placeholders](https://github.com/MobilGame06/soulshale-placeholders) to show the placeholders, and a
permissions plugin such as soulshale-perms.

**Back up `plugins/soulsilk/secret.key` with your worlds.** It seals the spawner items. Without it, the items
players already carry cannot be placed any more.

## For players

Mine a spawner with a **Silk Touch pickaxe**: it drops as an item that names its mob. Place it wherever you
like. Right-click a spawner with a spawn egg to change its mob.

![The inventory with the tooltip Zombie Spawner, Mob: Zombie](docs/images/tooltip.png)

*The mined spawner is an item that names its mob. Spawners stack by mob: carry them, store them, trade them.*

![A mob farm behind glass with a spawner, zombies, chests and hoppers](docs/images/farm.png)

*The zombie spawner, placed again in a mob farm.*

Who does not have the permission for a mob, or mines without Silk Touch, breaks the spawner as in Vanilla:
it is gone and leaves experience. They are warned above the hotbar as soon as they start to mine it
(`warn-destroy`). Set `destroyable = false` to refuse that break instead. Players in creative mode break
spawners without a drop.

![The warning above the hotbar while mining a spawner with a wooden pickaxe](docs/images/warning.png)

*The warning comes before the spawner is gone.*

## Commands

`/soulsilk` (or `/silkspawners`) lists the commands you may use; a click types one into the chat.

| Command | Does | Permission |
|---|---|---|
| `/soulsilk give <players> <mob> [amount]` | gives spawner items | `soulsilk.command.give` |
| `/soulsilk set <mob>` | changes the spawner you look at | `soulsilk.command.set` |
| `/soulsilk entities` | lists the mobs | `soulsilk.command.entities` |
| `/soulsilk explosion <enable\|disable\|setting> <player>` | switches a player's explosions until they leave | `soulsilk.command.explosion` |
| `/soulsilk setup [confirm\|revert]` | opens spawners to every player, or closes them again | `soulsilk.command.setup` |
| `/soulsilk reload` | reads `config.toml` again | `soulsilk.command.reload` |
| `/soulsilk version` | shows the version | `soulsilk.command.version` |

`empty` is the name of a spawner without a mob. `set` asks protection plugins that answer the server's
protection service, as for placing a block, and keeps to the server's spawn protection. When the protection
cannot be asked, the spawner stays as it is.

![The help of /soulsilk in the chat](docs/images/help.png)

## Permissions

Everything is for **operators only** until you give the permission away.

| Permission | Allows |
|---|---|
| `soulsilk.break.<mob>`, `soulsilk.break.*` | getting the item when mining a spawner of the mob |
| `soulsilk.place.<mob>`, `soulsilk.place.*` | placing spawner items of the mob |
| `soulsilk.change.<mob>`, `soulsilk.change.*` | changing a spawner to the mob with a spawn egg |
| `soulsilk.command.give.<mob>`, `soulsilk.command.give.*` | giving the mob with `give`, together with `soulsilk.command.give` |
| `soulsilk.command.set.<mob>`, `soulsilk.command.set.*` | setting the mob with `set`, together with `soulsilk.command.set` |
| `soulsilk.explosion` | setting off the explosions of the config |

`<mob>` is the name from `/soulsilk entities`, for example `zombie`. A permission plugin can take single mobs
out of a `*`: deny `soulsilk.break.iron_golem` and grant `soulsilk.break.*`.

## Setup: spawners for everyone

`/soulsilk setup` shows what it does and asks you to confirm. After that every player can mine, place and
change spawners of every mob without permissions. `/soulsilk setup revert` takes it back.

> [!WARNING]
> Players who can move spawners can build **mob farms** of any mob they find, including iron golems, blazes
> and other sources of valuable drops. Think about your economy first, or give permissions per mob.

![The setup warning with the button to confirm](docs/images/setup.png)

## Configuration

`plugins/soulsilk/config.toml` sets the drop chance, the tool, the item's name and lore, messages, sounds and
explosions. See [docs/CONFIGURATION.md](docs/CONFIGURATION.md).

## Placeholders

With [soulshale-placeholders](https://github.com/MobilGame06/soulshale-placeholders), or any plugin that uses
the server's placeholder service:

| Placeholder | Value | Example |
|---|---|---|
| `%soulsilk_version%` | the plugin's version | `0.1.1` |
| `%soulsilk_setup%` | whether spawners are open to everyone | `no` |
| `%soulsilk_explosion%` | whether breaking a spawner sets off explosions for the player | `yes` |
| `%soulsilk_can_break_<mob>%` | whether the player gets the item of this mob | `%soulsilk_can_break_zombie%` → `yes` |
| `%soulsilk_can_place_<mob>%` | whether the player may place it | `no` |
| `%soulsilk_can_change_<mob>%` | whether the player may change a spawner to it | `no` |

## Good to know

- If you remove SoulSilk, its spawner items place empty spawners, as any renamed spawner item would.
- A plugin that switches off the drops of a block break, or the game rule `block_drops false`, does not stop
  the spawner item.
- A plugin that cancels the spawn of item entities keeps the item from appearing. SoulSilk then gives nothing
  and names the place in the log, because such a plugin may have handed the item out itself.
- Spawner items from `/give` or the creative inventory are Vanilla's own; SoulSilk leaves them alone.
- Explosions and pistons behave as in Vanilla: an exploded spawner drops nothing, pistons cannot move it.

## Coming from SilkSpawners

SoulSilk keeps the permissions' idea and the main commands. To let players place the spawner items they
already have, set `accept-silkspawners-items = true`. Those items carry no seal, so anybody who can write item
data could make their own: turn it off again when the old items are used up.

Not ported: editing the configuration and explosion tiers with commands, the locale command, the debug dump,
the update check and bStats, the ShopGUI+ hook, the developer API, and the other translations. Also
different:

- Only the tool in the main hand counts.
- A failed drop chance destroys the spawner, also with `destroyable = false`.

## License

[MIT](LICENSE). SoulSilk is a port of SilkSpawners, © 2024 SilkSpawners, by Cornelius May and contributors;
see [NOTICE](NOTICE). The MegaPanel name and logo are not covered by the MIT license.

---
Made by [MegaPanel](https://megapanel.cloud/) · Host your Soulshale server now at [megapanel.cloud](https://megapanel.cloud/)

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
