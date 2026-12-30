use std::hash::Hasher;

const SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;
const MIXES: [u64; 2] = [0xBF58_476D_1CE4_E5B9, 0x94D0_49BB_1331_11EB];

/// Interpreted, the hasher of the standard library costs more than everything else a widget does.
#[derive(Debug, Default)]
pub(super) struct Quick(u64);

impl Quick {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(23) ^ word).wrapping_mul(SPREAD);
    }
}

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.add(u64::from_le_bytes(word));
        }
        self.add(bytes.len() as u64);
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

    fn write_i32(&mut self, number: i32) {
        self.write_u32(number.cast_unsigned());
    }

    fn write_usize(&mut self, number: usize) {
        self.add(number as u64);
    }

    fn finish(&self) -> u64 {
        let [first, second] = MIXES;
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(first);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(second);
        mixed ^ (mixed >> 31)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::hash::Hash;

    use super::*;

    #[test]
    fn close_keys_are_far_from_each_other() {
        let of = |key: &dyn Fn(&mut Quick)| {
            let mut quick = Quick::default();
            key(&mut quick);
            quick.finish() as u32 >> 4
        };
        let numbers = (0..100_u32).flat_map(|seed| (0..100_u32).map(move |next| (seed, next)));
        let mut found: BTreeSet<u32> = numbers.map(|pair| of(&|quick| pair.hash(quick))).collect();
        let names: Vec<String> = (0..10_000).map(|number| format!("furni_{number}")).collect();
        found.extend(names.iter().map(|name| of(&|quick| name.hash(quick))));
        assert!(found.len() > 19_980, "{}", found.len());
    }
}
