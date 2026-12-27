use render::{Clip, Quad};

const BASE_GEOMETRY_SCALE: f64 = 64.0;

pub fn with_the_room(geometry_scale: f64, room_zoom: u32) -> i32 {
    ((geometry_scale / BASE_GEOMETRY_SCALE) * f64::from(room_zoom.max(1))).round().max(1.0) as i32
}

pub fn scale_quads(quads: &mut [Quad], (ox, oy): (f32, f32), scale: i32) {
    if scale == 1 {
        return;
    }
    let s = scale as f32;
    for q in quads {
        q.origin = [ox + (q.origin[0] - ox) * s, oy + (q.origin[1] - oy) * s];
        q.axis_x = [q.axis_x[0] * s, q.axis_x[1] * s];
        q.axis_y = [q.axis_y[0] * s, q.axis_y[1] * s];
        q.clip = match q.clip {
            Clip::Rect { x, y, w, h } => Clip::Rect { x: ox + (x - ox) * s, y: oy + (y - oy) * s, w: w * s, h: h * s },
            Clip::Circle { cx, cy, r } => Clip::Circle { cx: ox + (cx - ox) * s, cy: oy + (cy - oy) * s, r: r * s },
            Clip::None => Clip::None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_with_the_room_grows_in_whole_sizes_and_never_shrinks() {
        assert_eq!([(64.0, 1), (64.0, 2), (32.0, 1), (64.0, 0)].map(|(scale, zoom)| with_the_room(scale, zoom)), [1, 2, 1, 1]);
    }
}
