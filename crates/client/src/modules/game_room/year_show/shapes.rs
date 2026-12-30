use super::brush::{GOLD, ICE};
use super::tables::{DIGITS, LETTERS};

const HEART: f64 = 2.15;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub color: u32,
    pub opacity: f64,
}

pub fn title(words: &str, y: f64, scale: f64, colors: [u32; 4]) -> Vec<Point> {
    let mut points = Vec::new();
    let middle = words.chars().count() as f64 * 6.0 - 1.5;
    for (index, letter) in words.to_uppercase().chars().enumerate() {
        let Some((_, rows)) = LETTERS.iter().find(|(known, _)| *known == letter) else { continue };
        for (row, bits) in rows.iter().enumerate() {
            for column in (0..5).filter(|column| bits & (16 >> column) != 0) {
                for (right, down) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                    let x = ((index * 6 + column) * 2 + right) as f64 - middle;
                    let y = ((row * 2 + down) as f64 - 6.5) * scale + y - 64.0;
                    points.push(Point { x: x * scale, y, color: colors[row / 2], opacity: 1.0 });
                }
            }
        }
    }
    points
}

pub fn number(value: u32) -> Vec<Point> {
    let digits: Vec<usize> = value.to_string().bytes().map(|digit| usize::from(digit - b'0')).collect();
    let (cell, colors, scale) = match value {
        11.. => (5, GOLD, 2.16),
        10 => (4, ICE, 1.85),
        _ => (6, ICE, 1.85),
    };
    let half = if digits[0] == 1 { cell as f64 / 2.0 } else { 0.0 };
    let middle = ((digits.len() * 6 - 1) * cell - 1) as f64 / 2.0 + half;
    let mut points = Vec::new();
    for (index, &digit) in digits.iter().enumerate() {
        for down in 0..7 * cell {
            let color = colors[(3.8 * down as f64 / (7 * cell) as f64) as usize];
            for right in (0..5 * cell).filter(|right| DIGITS[digit][down / cell] & (16 >> (right / cell)) != 0) {
                let x = ((index * 6 * cell + right) as f64 - middle) * scale;
                let y = (down as f64 - (7 * cell - 1) as f64 / 2.0) * scale;
                points.push(Point { x, y, color, opacity: 1.0 });
            }
        }
    }
    points
}

#[derive(Debug, Clone)]
pub struct Heart {
    pub points: Vec<Point>,
    pub is_edge: Vec<bool>,
}

fn is_heart(row: i32, column: i32) -> f64 {
    let (x, y) = (f64::from(column) / 20.0, -f64::from(row) / 19.0 + 0.13);
    (x * x + y * y - 1.0).powi(3) - x * x * y.powi(3)
}

pub fn heart() -> Heart {
    let cells: Vec<(i32, i32)> = (-22..=22).flat_map(|row| (-25..=25).map(move |column| (row, column))).collect();
    let cells: Vec<(i32, i32)> = cells.into_iter().filter(|&(row, column)| is_heart(row, column) <= 0.0).collect();
    let point = |&(row, column): &(i32, i32)| {
        let (x, y, depth) = (f64::from(column) / 20.0, -f64::from(row) / 19.0 + 0.13, is_heart(row, column));
        let shine = (x + 0.56).powi(2) + (y - 0.74).powi(2) * 1.5;
        let color = if shine < 0.033 {
            0xFF_F4EA
        } else if shine < 0.095 {
            0xFF_ABB1
        } else if depth > -0.034 {
            0xFF_234D
        } else if y > 0.6 {
            0xFF_4975
        } else if y > -0.28 {
            0xFF_234D
        } else {
            0xEB_1654
        };
        Point { x: f64::from(column) * HEART, y: f64::from(row) * HEART, color, opacity: 1.0 }
    };
    let around = [(-2, 0), (-1, -1), (-1, 1), (0, -2), (0, 2), (1, -1), (1, 1), (2, 0)];
    let is_edge = |&(row, column): &(i32, i32)| around.iter().any(|(down, right)| !cells.contains(&(row + down, column + right)));
    Heart { points: cells.iter().map(point).collect(), is_edge: cells.iter().map(is_edge).collect() }
}
