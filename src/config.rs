//! The settings of `config.toml`.

use soulshale_plugin::raw;
use toml::{Table, Value};

use crate::logic::explosion::{self, Tier};
use crate::logic::label::Label;
use crate::logic::rules::BreakRules;

/// The `config.toml` a new server gets.
pub const DEFAULTS: &str = include_str!("../config.toml");

/// The newest `config-version` this build knows.
const VERSION: i64 = 1;
/// The most lines of lore and the longest line or name.
const MAX_LORE: usize = 16;
const MAX_TEXT: usize = 512;

/// Where values come from: the server's config, or a text in tests.
pub trait Source {
    /// The value at a dotted path.
    fn value(&self, key: &str) -> Option<Value>;
}

/// The config the server has read.
#[derive(Debug)]
pub struct ServerConfig;

impl Source for ServerConfig {
    fn value(&self, key: &str) -> Option<Value> {
        let text = raw::data::config_toml(key).ok()?;
        format!("v = {text}").parse::<Table>().ok()?.remove("v")
    }
}

/// The values of `config.toml`.
#[derive(Clone, Debug, PartialEq)]
pub struct Values {
    /// The rules of breaking.
    pub rules: BreakRules,
    /// The name and lore of spawner items.
    pub label: Label,
    /// Whether items of the Bukkit plugin SilkSpawners are taken.
    pub accept_silkspawners: bool,
    /// Breaking needs no permission.
    pub disable_break: bool,
    /// Placing needs no permission.
    pub disable_place: bool,
    /// Changing with spawn eggs needs no permission.
    pub disable_change: bool,
    /// Say why a break was refused.
    pub deny_break: bool,
    /// Say why a placement was refused.
    pub deny_place: bool,
    /// Say why a change was refused.
    pub deny_change: bool,
    /// Warn before a break that destroys the spawner.
    pub warn_destroy: bool,
    /// Play short sounds.
    pub sounds: bool,
    /// Explosions of every break.
    pub explosion_all: Vec<Tier>,
    /// Explosions of breaks without Silk Touch.
    pub explosion_normal: Vec<Tier>,
    /// Explosions of mined spawners.
    pub explosion_silktouch: Vec<Tier>,
}

impl Default for Values {
    fn default() -> Values {
        Values {
            rules: BreakRules::default(),
            label: Label::default(),
            accept_silkspawners: false,
            disable_break: false,
            disable_place: false,
            disable_change: false,
            deny_break: true,
            deny_place: true,
            deny_change: true,
            warn_destroy: true,
            sounds: true,
            explosion_all: Vec::new(),
            explosion_normal: Vec::new(),
            explosion_silktouch: Vec::new(),
        }
    }
}

/// Reads single values and reports the unusable ones.
struct Reader<'a, S, W> {
    source: &'a S,
    warn: W,
}

impl<S: Source, W: FnMut(String)> Reader<'_, S, W> {
    /// The value at `key` read by `convert`; the default when it is missing or unusable.
    fn get<T>(&mut self, key: &str, default: T, convert: impl Fn(&Value) -> Option<T>) -> T {
        let Some(value) = self.source.value(key) else {
            return default;
        };
        convert(&value).unwrap_or_else(|| {
            (self.warn)(format!(
                "{key} = {value} is not usable; the default is used"
            ));
            default
        })
    }

    fn flag(&mut self, key: &str, default: bool) -> bool {
        self.get(key, default, Value::as_bool)
    }

    fn text(&mut self, key: &str, default: String) -> String {
        self.get(key, default, text)
    }

    fn tiers(&mut self, key: &str) -> Vec<Tier> {
        let Some(value) = self.source.value(key) else {
            return Vec::new();
        };
        explosion::parse(&value.to_string()).unwrap_or_else(|why| {
            (self.warn)(format!("{key}: {why}; no explosions from this list"));
            Vec::new()
        })
    }

    fn rules(&mut self) -> BreakRules {
        let default = BreakRules::default();
        BreakRules {
            drop_chance: self.get("spawner.drop-chance", default.drop_chance, |v| {
                let number = v
                    .as_integer()
                    .and_then(|i| i32::try_from(i).ok())
                    .map(f64::from)
                    .or_else(|| v.as_float())?;
                (0.0..=100.0).contains(&number).then_some(number)
            }),
            destroyable: self.flag("spawner.destroyable", default.destroyable),
            pickaxe_required: self.flag("spawner.pickaxe-required", default.pickaxe_required),
            silk_touch_required: self
                .flag("spawner.silk-touch-required", default.silk_touch_required),
            silk_touch_level: self.get("spawner.silk-touch-level", default.silk_touch_level, |v| {
                let level = u32::try_from(v.as_integer()?).ok()?;
                (1..=255).contains(&level).then_some(level)
            }),
        }
    }
}

fn text(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    (text.len() <= MAX_TEXT).then(|| text.to_owned())
}

impl Values {
    /// Reads every value; `warn` hears about the unusable ones.
    pub fn read(source: &impl Source, warn: impl FnMut(String)) -> Values {
        let default = Values::default();
        let mut read = Reader { source, warn };
        if let Some(version) = source.value("config-version").and_then(|v| v.as_integer())
            && version > VERSION
        {
            (read.warn)(format!(
                "config-version {version} is newer than this plugin knows"
            ));
        }
        Values {
            rules: read.rules(),
            label: Label {
                name: read.text("item.name", default.label.name),
                lore: read.get("item.lore", default.label.lore, |v| {
                    let lines = v.as_array()?;
                    (lines.len() <= MAX_LORE)
                        .then(|| lines.iter().map(text).collect())
                        .flatten()
                }),
            },
            accept_silkspawners: read.flag("item.accept-silkspawners-items", false),
            disable_break: read.flag("permissions.disable-break", false),
            disable_place: read.flag("permissions.disable-place", false),
            disable_change: read.flag("permissions.disable-change", false),
            deny_break: read.flag("messages.deny-break", true),
            deny_place: read.flag("messages.deny-place", true),
            deny_change: read.flag("messages.deny-change", true),
            warn_destroy: read.flag("messages.warn-destroy", true),
            sounds: read.flag("messages.sounds", true),
            explosion_all: read.tiers("explosion.all"),
            explosion_normal: read.tiers("explosion.normal"),
            explosion_silktouch: read.tiers("explosion.silktouch"),
        }
    }

    /// Whether players can mine, place and change without permissions, as after `setup`.
    pub fn open(&self) -> bool {
        self.disable_break && self.disable_place && self.disable_change
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Text(Table);

    impl Source for Text {
        fn value(&self, key: &str) -> Option<Value> {
            let mut parts = key.split('.');
            let first = self.0.get(parts.next()?)?;
            parts
                .try_fold(first, |value, part| value.get(part))
                .cloned()
        }
    }

    fn read(toml: &str) -> (Values, Vec<String>) {
        let mut warnings = Vec::new();
        let values = Values::read(&Text(toml.parse().unwrap()), |w| warnings.push(w));
        (values, warnings)
    }

    #[test]
    fn the_shipped_config_holds_the_defaults() {
        assert_eq!(read(DEFAULTS), (Values::default(), Vec::new()));
        assert_eq!(read(""), (Values::default(), Vec::new()));
    }

    #[test]
    fn values_are_read_and_checked() {
        let (values, warnings) = read(
            "[spawner]\ndrop-chance = 12.5\nsilk-touch-level = 0\ndestroyable = false\n\
             [permissions]\ndisable-break = true\n[explosion]\nall = [{ power = 2 }]\n\
             normal = [{ power = 99 }]\n",
        );
        assert!((values.rules.drop_chance - 12.5).abs() < 1e-9);
        assert_eq!(values.rules.silk_touch_level, 1);
        assert!(!values.rules.destroyable);
        assert!(values.disable_break && !values.open());
        assert_eq!(values.explosion_all.len(), 1);
        assert!(values.explosion_normal.is_empty());
        assert_eq!(warnings.len(), 2, "{warnings:?}");
    }

    #[test]
    fn nonsense_keeps_the_defaults() {
        let (values, warnings) = read(
            "config-version = 2\n[spawner]\ndrop-chance = 101\n[item]\nname = 3\nlore = [1]\n",
        );
        assert_eq!(values, Values::default());
        assert_eq!(warnings.len(), 4, "{warnings:?}");
    }
}
