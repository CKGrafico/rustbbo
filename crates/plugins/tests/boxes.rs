use plugins::prelude::*;
use plugins::testing::Client;
use plugins::ui::{AvatarPose, AvatarSize, BarStyle, Kind, Memory, Widget};

#[plugin]
struct Shelf {
    #[default(vec!["Garden".to_owned(), "Winter".to_owned()])]
    looks: Vec<String>,
    worn: String,
    is_kept: bool,
}

#[actions]
impl Shelf {
    #[window("Shelf")]
    fn shelf(&mut self, ui: &mut Ui) {
        ui.scrollbar(Scrollbar::classic());
        ui.boxed(|ui| {
            for name in &self.looks {
                if ui.boxed(|ui| _ = ui.text(name)).color(Color::BLUE).clicked() {
                    self.worn.clone_from(name);
                }
            }
        });
        ui.across(|ui| self.is_kept |= ui.button("Keep").clicked()).scrollbar(Scrollbar::new().width(12));
    }
}

fn drawn(view: impl FnOnce(&mut Ui)) -> Vec<Widget> {
    Ui::draw(&mut Memory::default(), None, view)
}

#[test]
fn a_box_is_clicked_whole_and_what_it_has_is_used_as_anywhere() {
    let mut client = Client::with(Shelf::default());
    client.open(Shelf::SHELF).click("Winter");
    client.open(Shelf::SHELF).click("Keep");
    assert_eq!((client.plugin().worn.as_str(), client.plugin().is_kept), ("Winter", true));
}

#[test]
fn a_box_is_as_it_was_told() {
    let widgets =
        drawn(|ui| _ = ui.boxed(|_| {}).color(Color::BLUE).border(Color::BLACK).round(3).padding(0).width(32).height(56).middle());
    let Kind::Box { look, .. } = &widgets[0].kind else { panic!("a box") };
    assert_eq!(look.style, Style::new().color(Color::BLUE).border(Color::BLACK, 1).round(3));
    assert_eq!((look.padding, look.width, look.height, look.is_in_the_middle), (0, Some(32), Some(56), true));
}

#[test]
fn a_state_of_a_style_only_changes_what_it_says() {
    let style = Style::new().fade([Color::WHITE, Color::GREY]).round(6).hovered(|style| style.color(Color::RED));
    let looks = style.looks();
    assert_eq!((looks.usual.colors.len(), &looks.hovered.colors[..], looks.hovered.radii), (2, &[Color::RED][..], [6; 4]));
    assert_eq!((looks.pressed, looks.chosen, looks.focused, looks.disabled), (looks.hovered, looks.hovered, looks.usual, looks.usual));
}

#[test]
fn a_bar_only_changes_what_it_says() {
    let bar = Scrollbar::classic().thumb(Color::RED).buttons(10, Style::new().arrow(Color::WHITE));
    assert_eq!((bar.style, bar.track.is_none(), bar.width), (BarStyle::Classic, true, None));
    assert_eq!((bar.thumb.clone(), bar.styles().count()), (Some(Style::from(Color::RED)), 3));
}

#[plugin]
struct Gate {
    code: String,
    is_open: bool,
}

#[actions]
impl Gate {
    #[window("Gate")]
    fn gate(&mut self, ui: &mut Ui) {
        ui.header("The gate", |_| {}).style(Color::BLACK);
        ui.tab_style(Style::new().ink(Color::BLUE).chosen(|style| style.color(Color::WHITE)));
        ui.tab("Open it", |ui| {
            let is_told = ui.input("Code", &mut self.code).style(Color::WHITE).placeholder("1234").submitted();
            self.is_open |= ui.button("Open").style(Color::GREEN).tip("If you know the code").clicked() || is_told;
        });
    }
}

#[test]
fn what_has_a_style_is_used_as_what_has_none() {
    let mut client = Client::with(Gate::default());
    client.open(Gate::GATE).write("Code", "1234").click("Open");
    assert_eq!((client.plugin().code.as_str(), client.plugin().is_open), ("1234", true));
    let mut client = Client::with(Gate::default());
    client.open(Gate::GATE).submit("Code");
    assert!(client.plugin().is_open);
}

#[test]
fn an_avatar_does_all_that_it_is_told() {
    let look = Look::new("hd-180-1", Gender::Male);
    let widgets = drawn(|ui| {
        _ = ui
            .avatar(&look)
            .small()
            .effect(4)
            .holding(2)
            .dancing(Dance::Rollie)
            .sign(Sign::Heart)
            .posture(Posture::Sit)
            .facing(Direction::East);
        _ = ui.avatar(&look).effect(0).dancing(Dance::Stop).posture(Posture::Stand);
    });
    let Kind::PosedAvatar { facing, size, pose, .. } = &widgets[0].kind else { panic!("a posed avatar") };
    assert_eq!((*facing, *size, pose.effect, pose.hand_item), (Direction::East, AvatarSize::Small, Some(4), Some(2)));
    assert_eq!((pose.dance, pose.sign, pose.posture), (Some(Dance::Rollie), Some(Sign::Heart), Some(Posture::Sit)));
    assert!(matches!(&widgets[1].kind, Kind::PosedAvatar { pose, .. } if *pose == AvatarPose::default()));
}

#[test]
fn a_list_with_its_own_bar_is_still_that_list() {
    let widgets = drawn(|ui| _ = ui.list(90, |ui| _ = ui.text("One")).scrollbar(Scrollbar::hidden()).from_bottom());
    let Kind::Barred { bar, inside } = &widgets[0].kind else { panic!("a bar of its own") };
    assert_eq!(bar.style, BarStyle::Hidden);
    assert!(matches!(&inside[0].kind, Kind::ListFromBottom { height: 90, rows } if rows.len() == 1), "{inside:?}");
}
