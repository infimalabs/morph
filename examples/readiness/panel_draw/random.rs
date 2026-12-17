//! String seeds and unit-interval draws for synthetic offers.
use super::sha512;

#[path = "../../support/mt19937.rs"]
mod mt19937;
pub(super) use mt19937::Random;

impl Random {
    pub(super) fn label(s: &str) -> Self {
        // Seed integer: the big-endian bytes UTF-8 label || SHA-512(label).
        let hash = sha512::digest(s.as_bytes());
        let mut key: Vec<_> = hash
            .rchunks_exact(4)
            .map(|b| u32::from_be_bytes(b.try_into().unwrap()))
            .collect();
        key.extend(
            s.as_bytes()
                .rchunks(4)
                .map(|chunk| chunk.iter().fold(0u32, |n, &b| n << 8 | u32::from(b))),
        );
        Self::from_words(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn label_and_integer_seeds_match_reference_words() {
        let mut label = Random::label("steady 4000");
        let mut integer = Random::integer(2500);
        assert_eq!(
            std::array::from_fn(|_| label.word()),
            [
                936873596, 2514581995, 1795954639, 1071637541, 3748366738, 357323612, 3493601884,
                1398487552
            ]
        );
        assert_eq!(
            std::array::from_fn(|_| integer.word()),
            [
                3588707275, 53027311, 1015461255, 3389330399, 2240240305, 2339141879, 2133390459,
                1461248781
            ]
        );
    }
}
