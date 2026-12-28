use std::hash::Hasher;

const SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;
const HALF: u32 = 32;

#[derive(Debug, Default)]
pub struct Print(u64);

impl Print {
    fn add(&mut self, word: u64) {
        let mixed = (self.0 ^ word).wrapping_mul(SPREAD);
        self.0 = mixed ^ (mixed >> HALF);
    }
}

impl Hasher for Print {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.add(u64::from_le_bytes(*word));
        }
        if !rest.is_empty() {
            let mut last = [0; 8];
            last[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(last));
        }
    }

    fn write_u8(&mut self, number: u8) {
        self.add(number.into());
    }

    fn write_u32(&mut self, number: u32) {
        self.add(number.into());
    }

    fn write_u64(&mut self, number: u64) {
        self.add(number);
    }

    fn write_usize(&mut self, number: usize) {
        self.add(number as u64);
    }

    fn finish(&self) -> u64 {
        self.0.wrapping_mul(SPREAD)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::hash::Hash;

    use super::*;

    fn print(key: impl Hash) -> u64 {
        let mut print = Print::default();
        key.hash(&mut print);
        print.finish()
    }

    #[test]
    fn keys_that_look_alike_are_told_apart() {
        let mut lines = vec![vec![0u8; 64]];
        for at in 0..64 {
            for height in 1..=32 {
                let mut line = vec![0; 64];
                line[at] = height;
                lines.push(line);
            }
        }
        let pairs = (0..200).flat_map(|x| (0..200).map(move |y| (x, y)));
        assert_eq!(lines.iter().map(print).collect::<HashSet<_>>().len(), lines.len());
        assert_eq!(pairs.map(print).collect::<HashSet<_>>().len(), 40_000);
        let mut twice: Vec<Vec<i32>> = Vec::new();
        for (one, other) in (0..64).flat_map(|one| (one + 1..64).map(move |other| (one, other))) {
            for height in 1..10 {
                let mut line = vec![0; 64];
                (line[one], line[other]) = (height, 10 - height);
                twice.push(line);
            }
        }
        assert_eq!(twice.iter().map(print).collect::<HashSet<_>>().len(), twice.len());
        assert_ne!(print(["ab", "c"]), print(["a", "bc"]));
    }
}
