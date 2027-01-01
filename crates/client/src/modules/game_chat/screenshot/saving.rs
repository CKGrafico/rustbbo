use std::io;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use assets::image::Rgba;
use jiff::ZonedDateTime;

use crate::host::Ctx;
use crate::imaging::picture_file;
use crate::imaging::picture_notice::{Picture, tell_saved};

fn file_name(taken: &ZonedDateTime) -> String {
    format!("Habbo {}.{:03}.png", taken.strftime("%Y-%m-%d %H-%M-%S"), taken.millisecond())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Saved,
    Lost,
}

#[derive(Default)]
pub struct Saving(Vec<Receiver<io::Result<String>>>);

impl Saving {
    pub fn start(&mut self, develop: impl FnOnce() -> Rgba + Send + 'static) {
        self.write(move || Arc::new(develop()));
    }

    pub fn write(&mut self, picture: impl FnOnce() -> Arc<Rgba> + Send + 'static) {
        let name = file_name(&ZonedDateTime::now());
        let (sender, saved) = channel();
        platform::task::spawn("screenshot", move || async move {
            let _ = sender.send(picture_file::save(&name, &picture()));
        });
        self.0.push(saved);
    }

    pub fn follow(&mut self, ctx: &mut Ctx) -> Option<Outcome> {
        let mut last = None;
        self.0.retain(|saving| {
            let saved = match saving.try_recv() {
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => Err(io::ErrorKind::Interrupted.into()),
                Ok(saved) => saved,
            };
            tell_saved(ctx, Picture::Screenshot, &saved);
            last = Some(if saved.is_ok() { Outcome::Saved } else { Outcome::Lost });
            false
        });
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_only_named_by_their_date() {
        let taken: ZonedDateTime = "2026-03-04T05:06:07.089[UTC]".parse().unwrap();
        assert_eq!(file_name(&taken), "Habbo 2026-03-04 05-06-07.089.png");
    }
}
