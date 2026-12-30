use std::hash::{Hash, Hasher};

use avatar::compose::{Carry, Composer, EffectPose, Expression, Portrait, Pose, Posture, Scale};
use avatar::figure::parse_figure;
use plugins::ui::{AvatarPose, AvatarSize};
use render::{Clip, ComposeKind, Quad};

use super::pictures::avatar_size;
use crate::engine::compose::ImageKey;
use crate::host::State;
use crate::imaging::avatar_effect::{EffectPreview, frame_at};
use crate::imaging::portrait::{Faces, SHADOW, SHADOW_ALPHA, SHADOW_LIBRARY};
use crate::imaging::product_icon::centred_image;
use crate::modules::client_plugins::people::{dance_number, expression_number};

const LARGE_AVATAR: (i32, i32) = (125, 210);
const SMALL_AVATAR: (i32, i32) = (30, 54);
const LARGE: f32 = 2.0;
const FEET_ON_SHADOW: f32 = 5.0;
const FARTHEST: f32 = 20.0;

pub struct AvatarPlace<'a> {
    pub figure: &'a str,
    pub facing: u8,
    pub size: AvatarSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    frame: u32,
    epoch: u64,
    arrivals: u64,
}

impl Moment {
    pub fn now(state: &State) -> Self {
        Self { frame: frame_at(state.ui.time * 1000.0), epoch: state.assets.epoch(), arrivals: state.assets.arrivals() }
    }
}

#[derive(Default)]
pub struct Avatars {
    composer: Composer,
    posed: EffectPreview,
}

pub fn sized_avatar(size: AvatarSize) -> (i32, i32) {
    match size {
        AvatarSize::Usual => avatar_size(false),
        AvatarSize::Small => SMALL_AVATAR,
        AvatarSize::Large => LARGE_AVATAR,
    }
}

fn pose_of(pose: AvatarPose, facing: u8, frame: u32) -> Pose {
    let expression = pose.expression.and_then(expression_number).and_then(Expression::from_id);
    let is_asleep = expression == Some(Expression::Idle);
    Pose {
        posture: if pose.posture == Some(plugins::api::Posture::Sit) { Posture::Sit } else { Posture::Stand },
        dance: pose.dance.and_then(|dance| u8::try_from(dance_number(dance)).ok()).filter(|&dance| dance > 0),
        sign: pose.sign.map(|sign| sign as u32),
        carry: pose.hand_item.map(|item| Carry { item, using: false }),
        expression: expression.filter(|_| !is_asleep),
        sleep: is_asleep,
        effect: pose.effect.map(|id| EffectPose { id, start: 0 }),
        body: facing,
        head: facing,
        counter: frame,
        ..Pose::default()
    }
}

fn enlarged(state: &State, (middle, feet): (f32, f32), out: &mut Vec<Quad>) {
    let shadow = state.assets.peek(SHADOW_LIBRARY).and_then(|body| Some((body.sprite(SHADOW)?.0, body.sheet?)));
    let shadow = shadow.map(|(shadow, _)| centred_image(shadow, [middle, feet - FEET_ON_SHADOW]).tint(0xFF_FF_FF, SHADOW_ALPHA));
    out.splice(0..0, shadow);
    for quad in out.iter_mut() {
        let (width, height) = (quad.axis_x[0] * LARGE, quad.axis_y[1] * LARGE);
        quad.origin = quad.origin.map(|side| side.round() * LARGE);
        *quad = quad.scaled(width, height);
    }
}

fn around((width, height): (i32, i32), far: f32) -> Clip {
    Clip::Rect { x: -far, y: -far, w: width as f32 + 2.0 * far, h: height as f32 + 2.0 * far }
}

impl Avatars {
    pub fn draw(&mut self, state: &mut State, place: &AvatarPlace, pose: AvatarPose, out: &mut Vec<Quad>) {
        out.clear();
        let now = Moment::now(state);
        let Some(boot) = state.boot.clone() else { return };
        let (figure, size) = (parse_figure(place.figure), sized_avatar(place.size));
        let portrait = Portrait { scale: Scale::Large, dir: place.facing, head_only: false };
        let mut faces = Faces { avatar: &boot.content.avatar, gamedata: &boot.gamedata, assets: &mut state.assets };
        if pose == AvatarPose::default() && place.size == AvatarSize::Small {
            let image = faces.avatar_image(&mut self.composer, &mut state.compositions, &figure, portrait, true, None);
            out.extend(image.map(|image| {
                let (x, y) = ((size.0 - i32::from(image.w)) / 2, size.1 - i32::from(image.h));
                Quad::sprite(image, x as f32, y as f32, false).clip(around(size, 0.0))
            }));
            return;
        }
        let whole = match place.size {
            AvatarSize::Large => [size.0 as f32 / LARGE, size.1 as f32 / LARGE],
            AvatarSize::Usual => [size.0 as f32, size.1 as f32],
            AvatarSize::Small => [2.0 * size.0 as f32, 2.0 * size.1 as f32],
        };
        let middle = whole.map(|side| side / 2.0);
        faces.cropped(&mut self.composer, &figure, portrait, middle, out);
        let feet = out.iter().map(|quad| quad.origin[1] + quad.axis_y[1]).fold(0.0, f32::max);
        if pose != AvatarPose::default() {
            let Some((left, top)) = faces.standing_place(&mut self.composer, &figure, portrait, middle) else { return };
            let pose = pose_of(pose, place.facing, now.frame);
            self.posed.compose(&boot.content.avatar, &boot.gamedata, &mut state.assets, &figure, pose, out);
            let top = top - self.posed.lowered_by();
            out.iter_mut().for_each(|quad| *quad = quad.translated(left as f32, top as f32));
        }
        match place.size {
            AvatarSize::Usual => out.iter_mut().for_each(|quad| *quad = quad.clip(around(size, FARTHEST))),
            AvatarSize::Large => {
                enlarged(state, (middle[0], feet), out);
                out.iter_mut().for_each(|quad| *quad = quad.clip(around(size, 0.0)));
            }
            AvatarSize::Small => {
                let mut key = ahash::AHasher::default();
                (place.figure, place.facing, pose.effect, pose.hand_item, pose.dance.map(dance_number)).hash(&mut key);
                (pose.sign.map(|sign| sign as u32), pose.expression.and_then(expression_number), pose.posture.is_some()).hash(&mut key);
                let area = (size.0 as u32, size.1 as u32);
                let image = state.compositions.request_image(ImageKey(key.finish()), area, ComposeKind::Half, out);
                out.clear();
                out.push(Quad::sprite(image, 0.0, 0.0, false));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use plugins::api::{Expression as Gesture, Posture as Rest, Sign};
    use plugins::objects::Dance;

    use super::*;

    #[test]
    fn a_pose_says_everything_the_plugin_told() {
        let told =
            AvatarPose { effect: Some(4), hand_item: Some(2), dance: Some(Dance::DuckFunk), sign: Some(Sign::One), ..Default::default() };
        let pose = pose_of(told, 3, 9);
        assert_eq!((pose.effect.map(|effect| effect.id), pose.carry.map(|carry| carry.item), pose.dance), (Some(4), Some(2), Some(3)));
        assert_eq!((pose.sign, pose.body, pose.head, pose.counter, pose.posture), (Some(1), 3, 3, 9, Posture::Stand));
        let asleep = AvatarPose { expression: Some(Gesture::Sleep), posture: Some(Rest::Sit), ..Default::default() };
        let pose = pose_of(asleep, 2, 0);
        assert_eq!((pose.sleep, pose.expression, pose.posture), (true, None, Posture::Sit));
    }
}
