pub const COLORS: [u32; 9] = [6600182, 6737322, 15975495, 11771355, 15699855, 15966817, 14518460, 5229523, 15067631];

pub fn color(id: i32) -> Option<u32> {
    COLORS.get(usize::try_from(id).ok()?).copied()
}
