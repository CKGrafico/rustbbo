use plugins::prelude::*;
use plugins::testing::Client;

const SQUARE: i32 = 40;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Piece {
    column: i32,
    line: i32,
}

#[plugin]
struct Board {
    #[skip]
    pieces: Vec<Piece>,
    #[skip]
    drawn: Vec<Point>,
    #[skip]
    told: Vec<Gesture>,
    #[skip]
    turned: i32,
}

#[events]
impl Events for Board {
    fn started(&mut self) {
        self.pieces = vec![Piece { column: 0, line: 0 }, Piece { column: 1, line: 0 }];
    }
}

#[actions]
impl Board {
    #[window("Board")]
    fn board(&mut self, ui: &mut Ui) {
        let touch = ui
            .canvas(160, 160, |draw| {
                draw.rect((0, 0), (160, 160)).color(Color::WHITE);
                for (number, piece) in (0..).zip(&self.pieces) {
                    let middle = (piece.column * SQUARE + SQUARE / 2, piece.line * SQUARE + SQUARE / 2);
                    draw.circle(middle, 16).color(Color::RED).id(number).draggable();
                    draw.text(number, middle).centred().id(number).draggable();
                }
            })
            .follow_wheel()
            .touched();
        let Some(touch) = touch else { return };
        self.told.push(touch.gesture);
        if let Some((number, _)) = touch.dropped() {
            self.pieces[number as usize] = Piece { column: touch.at.x / SQUARE, line: touch.at.y / SQUARE };
        }
        match touch.gesture {
            Gesture::Dragged => self.drawn.extend(&touch.path),
            Gesture::Wheel(steps) => self.turned += steps,
            _ => {}
        }
    }
}

fn open() -> Client<Board> {
    Client::with(Board::default())
}

#[test]
fn a_piece_is_dragged_to_another_square() {
    let mut client = open();
    client.open(Board::BOARD).drag_figure(1, (100, 140));
    assert_eq!(client.plugin().pieces, [Piece { column: 0, line: 0 }, Piece { column: 2, line: 3 }]);
    assert_eq!(client.plugin().told, [Gesture::Pressed, Gesture::Released]);
}

#[test]
fn a_stroke_where_there_is_nothing_is_told_with_its_points() {
    let mut client = open();
    client.open(Board::BOARD).drag_canvas([(10, 100), (30, 100), (50, 110)]);
    assert_eq!(client.plugin().drawn, [(30, 100).into(), (50, 110).into()]);
    assert_eq!(client.plugin().told, [Gesture::Pressed, Gesture::Dragged, Gesture::Dragged, Gesture::Released]);
}

#[test]
fn a_click_and_the_wheel_are_told() {
    let mut client = open();
    client.open(Board::BOARD).click_figure(0).turn_wheel((5, 5), -2);
    assert_eq!(client.plugin().told, [Gesture::Pressed, Gesture::Clicked, Gesture::Wheel(-2)]);
    assert_eq!(client.plugin().turned, -2);
    assert!(client.open(Board::BOARD).shows("1"));
}

#[test]
#[should_panic(expected = "add `.follow_pointer()`")]
fn a_canvas_that_does_not_ask_for_the_pointer_says_how() {
    open().open(Board::BOARD).hover_canvas((5, 5));
}

#[plugin]
struct Map {
    #[skip]
    lines: Vec<i32>,
    #[skip]
    is_red: bool,
}

#[actions]
impl Map {
    #[window("Map")]
    fn map(&mut self, ui: &mut Ui) {
        ui.canvas(100, 100, |draw| {
            for (at, length) in (0..).zip(&self.lines) {
                draw.layer(length, |draw| {
                    let color = if self.is_red { Color::RED } else { Color::BLUE };
                    draw.line((0, at), (*length, at)).color(color);
                });
            }
            draw.text("Over them", (0, 0));
        });
    }
}

#[test]
fn the_layers_keep_their_order_and_follow_their_key() {
    let mut client = Client::with(Map { lines: vec![5, 6, 7], ..Map::default() });
    let drawn = |client: &mut Client<Map>| client.open(Map::MAP).canvas().len();
    assert_eq!((drawn(&mut client), drawn(&mut client)), (4, 4));
    assert!(client.open(Map::MAP).shows("Over them"));
}

#[test]
#[should_panic(expected = "put in its key everything it depends on")]
fn a_key_that_forgets_something_is_found_out() {
    let mut client = Client::with(Changing::default());
    client.open(Changing::MAP);
    client.wait(Duration::from_secs(1));
}

#[plugin]
struct Changing {
    #[skip]
    drawings: i32,
}

#[actions]
impl Changing {
    #[window("Map")]
    fn map(&mut self, ui: &mut Ui) {
        self.drawings += 1;
        ui.canvas(100, 100, |draw| draw.layer("always the same", |draw| _ = draw.circle((self.drawings, 0), 5)));
    }
}

#[plugin]
struct Trend {
    #[skip]
    clicked: Option<u32>,
}

#[actions]
impl Trend {
    #[window("Trend")]
    fn trend(&mut self, ui: &mut Ui) {
        let touch = ui.canvas(100, 100, |draw| _ = draw.path([(0, 0), (50, 50), (100, 0)]).width(4).id(3)).touched();
        self.clicked = touch.and_then(|touch| touch.clicked()).or(self.clicked);
    }
}

#[test]
fn a_path_is_touched_along_all_its_points() {
    let mut client = Client::with(Trend::default());
    client.open(Trend::TREND).click_canvas((25, 60));
    assert_eq!(client.plugin().clicked, None);
    client.open(Trend::TREND).click_canvas((75, 26));
    assert_eq!(client.plugin().clicked, Some(3));
}
