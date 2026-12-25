# Configuration

`plugins/soulsilk/config.toml` is written on the first start. `/soulsilk reload` reads it again; a value that
cannot be used is named in the log and its default counts.

## Back up `secret.key`

`plugins/soulsilk/secret.key` is made on the first start and seals every spawner item. **Back it up with your
worlds**, and take it along when you move the server. Without the file, or with another one, no spawner that
was mined before can be placed again; the items stay, but the server refuses them. Keep it private: whoever
has it can forge spawner items.

## `[spawner]`

| Key | Default | Meaning |
|---|---|---|
| `drop-chance` | `100` | chance in percent that a mined spawner drops; otherwise it shatters |
| `destroyable` | `true` | `false`: who would get nothing cannot break spawners at all |
| `pickaxe-required` | `true` | only a tool of `#minecraft:pickaxes` mines spawners |
| `silk-touch-required` | `true` | the tool needs Silk Touch |
| `silk-touch-level` | `1` | the lowest level that counts |

Vanilla breaks a spawner slowly without a pickaxe, also with `pickaxe-required = false`.

## `[item]`

| Key | Default | Meaning |
|---|---|---|
| `name` | `<yellow>{entity} Spawner` | name of spawner items, [MiniMessage](https://docs.advntr.dev/minimessage/format.html) |
| `lore` | `["<gray>Mob: <white>{entity}"]` | up to 16 lines |
| `accept-silkspawners-items` | `false` | place unsealed items of the Bukkit plugin SilkSpawners, if the server knows their mob |

`{entity}` is the mob's name in the language of each player's game. Items that were already mined keep their
name and lore. A name or lore the server cannot use is named in the log and by `/soulsilk reload`; spawner
items then carry the default text.

## `[permissions]`

| Key | Default | Meaning |
|---|---|---|
| `disable-break` | `false` | everyone gets mined spawners |
| `disable-place` | `false` | everyone places spawner items |
| `disable-change` | `false` | everyone changes spawners with spawn eggs |

`/soulsilk setup` sets all three to `true` after a confirmation, `/soulsilk setup revert` to `false`. Only these
lines change; your comments stay.

> [!WARNING]
> Players who can move spawners can build **mob farms** of any mob they find.

## `[messages]`

`deny-break`, `deny-place` and `deny-change` (all `true`) tell players why something was refused.
`warn-destroy` (`true`) warns above the hotbar when somebody starts to mine a spawner they would destroy,
for lack of the permission or of Silk Touch.
`sounds` (`true`) plays a short sound when a spawner is taken, placed, refused or shattered.

The texts are in `plugins/soulsilk/lang/`; a new file there adds a language.

## `[explosion]`

Explosions when a spawner is broken, for players with `soulsilk.explosion` (or switched on with
`/soulsilk explosion enable <player>`).

The explosion counts as the player's, so protection plugins see who set it off, and it hurts that player too.
The blocks it breaks drop as after a creeper's explosion, which the game rule for mob explosion drop decay
decides.

| List | Counts for |
|---|---|
| `normal` | spawners destroyed, for example without Silk Touch |
| `silktouch` | spawners mined |
| `all` | both |

A list holds tiers:

```toml
silktouch = [
    { chance = 5, power = 4.0, set-fire = true },
    { chance = 20, power = 2.0, break-blocks = false },
]
```

| Key | Default | Meaning |
|---|---|---|
| `power` | required | 0 to 16; TNT is 4. 0 is a share without explosion |
| `chance` | `100` | share in percent |
| `set-fire` | `false` | the explosion sets fire |
| `break-blocks` | `true` | the explosion breaks blocks |

One tier is drawn for each break. When the chances add up to less than 100, the rest is no explosion; when they
add up to more, they count as weights. A mined spawner item survives its own explosion.
