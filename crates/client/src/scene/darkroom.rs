use assets::image::Rgba;
use render::{CaptureScene, DrawList, Pixels, Quad, Readback, Renderer};

struct Negative {
    key: i32,
    size: (u32, u32),
}

#[derive(Default)]
enum Stage {
    #[default]
    Free,
    Asked(Negative, Box<DrawList>),
    Developing(Negative, Readback),
    Done(i32, Option<Rgba>),
}

#[derive(Default)]
pub struct Darkroom {
    stage: Stage,
}

impl Darkroom {
    pub fn is_free(&self) -> bool {
        matches!(self.stage, Stage::Free)
    }

    pub fn ask(&mut self, key: i32, (width, height): (i32, i32), quads: Vec<Quad>) {
        let size = (width.max(1) as u32, height.max(1) as u32);
        let mut list = DrawList::default();
        list.quads = quads;
        self.stage = Stage::Asked(Negative { key, size }, Box::new(list));
    }

    pub fn take(&mut self) -> Option<(i32, Option<Rgba>)> {
        match std::mem::take(&mut self.stage) {
            Stage::Done(key, image) => Some((key, image)),
            other => {
                self.stage = other;
                None
            }
        }
    }

    pub fn run(&mut self, renderer: &mut Renderer) {
        self.stage = match std::mem::take(&mut self.stage) {
            Stage::Asked(negative, list) => {
                let scene = CaptureScene { quads: 0..list.quads.len(), origin: [0.0; 2], background: None };
                match renderer.capture_pixels(&list, &scene, negative.size) {
                    Some(readback) => Stage::Developing(negative, readback),
                    None => Stage::Done(negative.key, None),
                }
            }
            Stage::Developing(negative, readback) => match renderer.read_back(&readback) {
                Pixels::Waiting => Stage::Developing(negative, readback),
                Pixels::Ready(pixels) => {
                    let (width, height) = negative.size;
                    Stage::Done(negative.key, Some(Rgba { width, height, pixels }))
                }
                Pixels::Lost(reason) => {
                    log::warn!("picture of {}: {reason}", negative.key);
                    Stage::Done(negative.key, None)
                }
            },
            stage => stage,
        };
    }
}
