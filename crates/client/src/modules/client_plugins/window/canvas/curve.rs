const STEP: f32 = 3.0;
pub const MOST_STEPS: f32 = 128.0;

pub type Spot = [f32; 2];

fn slopes(points: &[Spot]) -> Vec<f32> {
    let steps: Vec<f32> = points.windows(2).map(|pair| (pair[1][1] - pair[0][1]) / (pair[1][0] - pair[0][0])).collect();
    let mut slopes = Vec::with_capacity(points.len());
    slopes.extend(steps.first());
    for (at, pair) in steps.windows(2).enumerate() {
        let (before, after) = (points[at + 1][0] - points[at][0], points[at + 2][0] - points[at + 1][0]);
        let is_a_peak = pair[0] * pair[1] <= 0.0;
        let (one, other) = (2.0 * after + before, after + 2.0 * before);
        slopes.push(if is_a_peak { 0.0 } else { (one + other) / (one / pair[0] + other / pair[1]) });
    }
    slopes.extend(steps.last());
    slopes
}

fn tangents(points: &[Spot]) -> Vec<Spot> {
    let last = points.len() - 1;
    let side = |at: usize, axis: usize| (points[(at + 1).min(last)][axis] - points[at.saturating_sub(1)][axis]) / 2.0;
    (0..=last).map(|at| [side(at, 0), side(at, 1)]).collect()
}

fn hermite([from, to]: [f32; 2], [leaves, arrives]: [f32; 2], t: f32) -> f32 {
    let (square, cube) = (t * t, t * t * t);
    (2.0 * cube - 3.0 * square + 1.0) * from
        + (cube - 2.0 * square + t) * leaves
        + (3.0 * square - 2.0 * cube) * to
        + (cube - square) * arrives
}

pub fn goes_right(points: &[Spot]) -> bool {
    points.windows(2).all(|pair| pair[1][0] > pair[0][0])
}

pub fn curved(points: &[Spot]) -> Vec<Spot> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let slopes = goes_right(points).then(|| slopes(points));
    let tangents = if slopes.is_some() { Vec::new() } else { tangents(points) };
    let mut curve = vec![points[0]];
    for (at, pair) in points.windows(2).enumerate() {
        let [from, to] = [pair[0], pair[1]];
        let (across, down) = (to[0] - from[0], to[1] - from[1]);
        let steps = (across.hypot(down) / STEP).ceil().clamp(1.0, MOST_STEPS);
        for step in 1..=steps as usize {
            let t = step as f32 / steps;
            curve.push(match &slopes {
                Some(slopes) => [from[0] + across * t, hermite([from[1], to[1]], [slopes[at] * across, slopes[at + 1] * across], t)],
                None => [0, 1].map(|axis| hermite([from[axis], to[axis]], [tangents[at][axis], tangents[at + 1][axis]], t)),
            });
        }
    }
    curve
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_goes_through_its_points_and_never_higher_than_them() {
        let points = [[0.0, 50.0], [20.0, 10.0], [40.0, 12.0], [60.0, 90.0], [80.0, 90.0]];
        let curve = curved(&points);
        assert!(curve.len() > 40);
        for point in points {
            assert!(curve.iter().any(|at| (at[0] - point[0]).abs() < 0.01 && (at[1] - point[1]).abs() < 0.01), "{point:?}");
        }
        for pair in points.windows(2) {
            let (least, most) = (pair[0][1].min(pair[1][1]) - 0.01, pair[0][1].max(pair[1][1]) + 0.01);
            let inside = curve.iter().filter(|at| (pair[0][0]..=pair[1][0]).contains(&at[0]));
            assert!(inside.into_iter().all(|at| (least..=most).contains(&at[1])), "it invents nothing between {pair:?}");
        }
    }

    #[test]
    fn a_curve_can_turn_back() {
        let curve = curved(&[[0.0, 0.0], [50.0, 0.0], [50.0, 50.0], [0.0, 50.0]]);
        assert!(curve.iter().flatten().all(|side| side.is_finite()));
        assert_eq!((curve.first(), curve.last()), (Some(&[0.0, 0.0]), Some(&[0.0, 50.0])));
    }
}
