//! The explosions a mined spawner can set off.

use toml::Table;
use toml::Value;

/// The strongest explosion the config can ask for.
pub const MAX_POWER: f64 = 16.0;

/// One possible explosion and its share of the roll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tier {
    /// Its share in percent.
    pub chance: f64,
    /// Its strength (TNT is 4); 0 is a share without an explosion.
    pub power: f32,
    /// Whether it sets fire.
    pub fire: bool,
    /// Whether it breaks blocks.
    pub break_blocks: bool,
}

/// Reads a list of tiers as TOML writes it, `[{ power = 2.0 }]`; the message says what is
/// wrong with the first broken one.
pub fn parse(toml: &str) -> Result<Vec<Tier>, String> {
    let table: Table = format!("tiers = {toml}")
        .parse()
        .map_err(|_| "it is not a list".to_owned())?;
    let Some(Value::Array(list)) = table.get("tiers") else {
        return Err("it is not a list".to_owned());
    };
    list.iter()
        .enumerate()
        .map(|(i, entry)| tier(entry).map_err(|why| format!("tier {}: {why}", i + 1)))
        .collect()
}

fn tier(entry: &Value) -> Result<Tier, &'static str> {
    let table = entry.as_table().ok_or("it is not a table")?;
    let number = |key: &str| match table.get(key) {
        Some(Value::Integer(v)) => i32::try_from(*v)
            .map(|v| Some(f64::from(v)))
            .map_err(|_| ()),
        Some(Value::Float(v)) if v.is_finite() => Ok(Some(*v)),
        Some(_) => Err(()),
        None => Ok(None),
    };
    let flag = |key: &str, default: bool| match table.get(key) {
        Some(value) => value
            .as_bool()
            .ok_or("set-fire and break-blocks are true or false"),
        None => Ok(default),
    };
    let power = number("power")
        .ok()
        .flatten()
        .filter(|p| (0.0..=MAX_POWER).contains(p))
        .ok_or("power must be a number from 0 to 16")?;
    let chance = number("chance")
        .ok()
        .map(|c| c.unwrap_or(100.0))
        .filter(|c| (0.0..=100.0).contains(c))
        .ok_or("chance must be a number from 0 to 100")?;
    #[allow(clippy::cast_possible_truncation, reason = "0 to 16")]
    let power = power as f32;
    Ok(Tier {
        chance,
        power,
        fire: flag("set-fire", false)?,
        break_blocks: flag("break-blocks", true)?,
    })
}

/// The tiers of a case and those that always apply, the strongest first.
pub fn combined(case: &[Tier], all: &[Tier]) -> Vec<Tier> {
    let mut tiers: Vec<Tier> = case.iter().chain(all).copied().collect();
    tiers.sort_by(|a, b| b.power.total_cmp(&a.power));
    tiers
}

/// Draws at most one explosion with `roll`, a number from 0 up to 1. Shares below 100 %
/// leave the rest without one; shares above it are scaled down.
pub fn draw(tiers: &[Tier], roll: f64) -> Option<Tier> {
    let total: f64 = tiers.iter().map(|t| t.chance).sum();
    let roll = roll * total.max(100.0);
    let mut sum = 0.0;
    let tier = tiers.iter().find(|tier| {
        sum += tier.chance;
        roll < sum
    })?;
    (tier.power > 0.0).then_some(*tier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_are_read_with_their_defaults() {
        let tiers = parse("[{ power = 2 }, { chance = 10.5, power = 8.0, set-fire = true, break-blocks = false }]")
            .unwrap();
        assert_eq!(
            tiers[0],
            Tier {
                chance: 100.0,
                power: 2.0,
                fire: false,
                break_blocks: true
            }
        );
        assert_eq!(
            tiers[1],
            Tier {
                chance: 10.5,
                power: 8.0,
                fire: true,
                break_blocks: false
            }
        );
        assert_eq!(parse("[]").unwrap(), []);
    }

    #[test]
    fn broken_tiers_are_refused() {
        for toml in [
            "3",
            "[3]",
            "[{ chance = 50 }]",
            "[{ power = 99 }]",
            "[{ power = -1 }]",
            "[{ power = nan }]",
            "[{ power = 1, chance = 101 }]",
            "[{ power = 1, set-fire = 1 }]",
        ] {
            assert!(parse(toml).is_err(), "{toml}");
        }
        assert_eq!(
            parse("[{ power = 1 }, { power = 20 }]").unwrap_err(),
            "tier 2: power must be a number from 0 to 16"
        );
    }

    #[test]
    fn one_roll_picks_at_most_one_tier() {
        let tiers = parse("[{ chance = 30, power = 4 }, { chance = 50, power = 2 }]").unwrap();
        let power = |roll| draw(&tiers, roll).map(|t| t.power);
        assert_eq!(power(0.0), Some(4.0));
        assert_eq!(power(0.29), Some(4.0));
        assert_eq!(power(0.31), Some(2.0));
        assert_eq!(power(0.79), Some(2.0));
        assert_eq!(power(0.81), None);
        assert_eq!(draw(&[], 0.0), None);
        let calm = parse("[{ power = 0 }]").unwrap();
        assert_eq!(draw(&calm, 0.5), None);
    }

    #[test]
    fn shares_above_a_hundred_are_scaled_down() {
        let all = parse("[{ chance = 100, power = 2 }]").unwrap();
        let normal = parse("[{ chance = 100, power = 4 }]").unwrap();
        let tiers = combined(&normal, &all);
        assert_eq!(draw(&tiers, 0.49).map(|t| t.power), Some(4.0));
        assert_eq!(draw(&tiers, 0.51).map(|t| t.power), Some(2.0));
    }
}
