//! How far a plugin gets, the same in the client and in the pretend one of the tests.

use std::time::Duration;

/// How many things a plugin can ask the client in one go.
pub const MOST_CALLS: u32 = 10_000;
/// The shortest time between two runs of a method with `#[every]`.
pub const SHORTEST_PERIOD: Duration = Duration::from_millis(100);
/// The shortest time a timer waits.
pub const SHORTEST_WAIT: Duration = Duration::from_millis(50);
/// How many timers a plugin can have at the same time.
pub const MOST_TIMERS: usize = 64;
/// How many questions of a plugin wait for the player at the same time.
pub const MOST_QUESTIONS: usize = 3;
/// The letters of the longest thing that is said, or written in the chat box.
pub const LONGEST_SPEECH: usize = 100;
/// The letters of the longest motto.
pub const LONGEST_MOTTO: usize = 38;
/// How often what is open is drawn again although nothing happens.
pub const REDRAW: Duration = Duration::from_millis(250);
/// The letters of the longest address a plugin can ask for.
pub const LONGEST_ADDRESS: usize = 2_000;
/// The pixels of the longest side of a canvas.
pub const LONGEST_CANVAS: u32 = 2_000;
/// How many things a view can draw in its canvases, all of them together.
pub const MOST_FIGURES: usize = 10_000;
/// The corners of a polygon.
pub const MOST_CORNERS: usize = 64;
/// The points of a path.
pub const MOST_POINTS: usize = 1_000;
/// How many times larger a canvas can be seen.
pub const MOST_ZOOM: u32 = 16;
/// The points of a movement that are told at once.
pub const LONGEST_PATH: usize = 256;
