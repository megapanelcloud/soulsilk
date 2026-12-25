# Changelog

## 0.1.1

- `/soulsilk set` changes nothing when the protection cannot be asked; until now it went ahead.
- The optional explosions count as the player's who broke the spawner, so protection plugins see who it was.
  The player is still hurt by them. Blocks they break now drop as after a creeper's explosion.
- A spawner item with unreadable data is refused; until now it was placed as an empty spawner.
- `/soulsilk setup` writes `config.toml` in the background and makes sure it is on the disk before it
  replaces the old file. The console reads the answer in the log.
- The configuration guide says to back up `secret.key`.

## 0.1.0

First version: a native port of SilkSpawners for Soulshale.

- Mine spawners with a Silk Touch pickaxe and place them again, with all their settings.
- Sealed spawner items, permissions per mob, `setup`.
- Commands to give and change spawners, optional explosions.
- A warning above the hotbar when somebody starts to mine a spawner they would destroy.
- The mined spawner is dropped as an item of its own, not as one of the block's drops, so plugins that
  replace those do not throw it away. A plugin that takes the item as it appears gets the only one.
- A name or lore the server cannot use is logged and replaced by the default text; no spawner is lost.
- `set` keeps to the server's spawn protection.
- Placeholders, English and German.
