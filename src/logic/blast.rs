//! What an explosion does to a player: the game's own formulas, for the one player the server
//! leaves out, the one who set it off.

/// A position or a direction.
pub type Point = [f64; 3];

/// The width of a player.
const WIDTH: f64 = 0.6;
/// What gravity takes per tick from a player who stands.
const RESTING_FALL: f64 = 0.0784;

/// What an explosion does to a player in its reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The damage before armour and effects.
    pub damage: f32,
    /// The velocity it gives a standing player, in blocks per tick. The game adds its push to
    /// the velocity, a plugin can only replace it, so it holds what gravity had taken.
    pub velocity: Point,
}

/// The height of a player whose eyes are that far above the feet: standing, sneaking or lying.
fn height(eye_above: f64) -> f64 {
    if eye_above > 1.5 {
        1.8
    } else if eye_above > 1.0 {
        1.5
    } else {
        WIDTH
    }
}

/// The shares of one side of a player's box the game looks at: every step from 0 up to 1.
fn shares(size: f64) -> impl Iterator<Item = f64> + Clone {
    let step = 1.0 / (size * 2.0 + 1.0);
    (0_u32..)
        .map(move |i| f64::from(i) * step)
        .take_while(|share| *share <= 1.0)
}

/// The points of a player's body an explosion is seen from, as Vanilla's `getSeenPercent`
/// spreads them.
pub fn body_points(feet: Point, eye_above: f64) -> Vec<Point> {
    let tall = height(eye_above);
    let step = 1.0 / (WIDTH * 2.0 + 1.0);
    // Vanilla centres the columns this way.
    let shift = (1.0 - (1.0 / step).floor() * step) / 2.0;
    let side = |share: f64| share * WIDTH - WIDTH / 2.0 + shift;
    let mut points = Vec::new();
    for x in shares(WIDTH) {
        for y in shares(tall) {
            for z in shares(WIDTH) {
                points.push([feet[0] + side(x), feet[1] + y * tall, feet[2] + side(z)]);
            }
        }
    }
    points
}

fn between(from: Point, to: Point) -> Point {
    [to[0] - from[0], to[1] - from[1], to[2] - from[2]]
}

fn length(v: Point) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// What an explosion of `radius` does to a player of whose body it sees the share `seen`;
/// `None` out of its reach. `resistance` is the knockback resistance from 0 to 1.
pub fn hit(
    center: Point,
    feet: Point,
    eye: Point,
    radius: f32,
    seen: f64,
    resistance: f64,
) -> Option<Hit> {
    let reach = f64::from(radius) * 2.0;
    let distance = length(between(center, feet)) / reach;
    if !(reach > 0.0 && distance <= 1.0) {
        return None;
    }
    let power = (1.0 - distance) * seen;
    #[allow(clippy::cast_possible_truncation, reason = "a few hundred at most")]
    let damage = (f64::midpoint(power * power, power) * 7.0 * reach + 1.0) as f32;
    let away = between(center, eye);
    let strength = power * (1.0 - resistance).max(0.0);
    let scale = strength / length(away).max(f64::EPSILON);
    let [x, y, z] = away.map(|x| x * scale);
    Some(Hit {
        damage,
        velocity: [x, y - RESTING_FALL, z],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTER: Point = [0.5, 0.5, 0.5];

    #[test]
    fn a_body_is_looked_at_from_the_points_of_the_game() {
        let points = body_points([10.0, 64.0, 10.0], 1.62);
        // 3 columns, 5 heights, 3 rows.
        assert_eq!(points.len(), 45);
        assert!(points.iter().all(|p| (9.7..=10.3).contains(&p[0])
            && (64.0..=65.8).contains(&p[1])
            && (9.7..=10.3).contains(&p[2])));
        // Lying down the body is as high as wide.
        assert_eq!(body_points([0.0, 0.0, 0.0], 0.4).len(), 27);
    }

    #[test]
    fn close_and_seen_explosions_hurt_most() {
        let feet = [0.5, 0.0, 2.5];
        let eye = [0.5, 1.62, 2.5];
        let open = hit(CENTER, feet, eye, 4.0, 1.0, 0.0).unwrap();
        // distance = sqrt(4.25) / 8, power = 0.742: (0.742² + 0.742) / 2 * 56 + 1.
        assert!((open.damage - 37.2).abs() < 0.1, "{}", open.damage);
        let push = |hit: Hit| {
            let [x, y, z] = hit.velocity;
            [x, y + RESTING_FALL, z]
        };
        assert!(
            push(open)[2] > 0.0 && push(open)[1] > 0.0,
            "away from the blast"
        );
        assert!((length(push(open)) - 0.742).abs() < 0.001);
        let covered = hit(CENTER, feet, eye, 4.0, 0.0, 0.0).unwrap();
        assert!((covered.damage - 1.0).abs() < f32::EPSILON);
        let braced = hit(CENTER, feet, eye, 4.0, 1.0, 1.0).unwrap();
        assert!(length(push(braced)) < f64::EPSILON);
    }

    #[test]
    fn out_of_reach_nothing_happens() {
        let far = [0.5, 0.0, 9.0];
        assert_eq!(hit(CENTER, far, far, 4.0, 1.0, 0.0), None);
        assert_eq!(hit(CENTER, CENTER, CENTER, 0.0, 1.0, 0.0), None);
    }
}
