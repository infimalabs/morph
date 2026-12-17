//! MT19937 seeded by `init_by_array` for frozen experiment tapes (not a library RNG).
const N: usize = 624;
pub(crate) struct Random {
    words: [u32; N],
    at: usize,
}

impl Random {
    // MT19937 init_by_array, with the least significant seed word first.
    pub(crate) fn from_words(key: &[u32]) -> Self {
        let mut words = [0u32; N];
        words[0] = 19650218;
        for i in 1..N {
            let x = words[i - 1];
            words[i] = (x ^ (x >> 30))
                .wrapping_mul(1812433253)
                .wrapping_add(i as u32);
        }
        let (mut i, mut j) = (1, 0);
        for _ in 0..N.max(key.len()) {
            let x = words[i - 1];
            words[i] = (words[i] ^ (x ^ (x >> 30)).wrapping_mul(1664525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            i += 1;
            if i == N {
                words[0] = words[N - 1];
                i = 1;
            }
            j += 1;
            if j == key.len() {
                j = 0;
            }
        }
        for _ in 1..N {
            let x = words[i - 1];
            words[i] = (words[i] ^ (x ^ (x >> 30)).wrapping_mul(1566083941)).wrapping_sub(i as u32);
            i += 1;
            if i == N {
                words[0] = words[N - 1];
                i = 1;
            }
        }
        words[0] = 1 << 31;
        Self { words, at: N }
    }

    #[allow(dead_code, reason = "some replay targets seed from label words")]
    pub(crate) fn integer(seed: i64) -> Self {
        let n = seed.unsigned_abs();
        let key = [n as u32, (n >> 32) as u32];
        Self::from_words(&key[..if key[1] == 0 { 1 } else { 2 }])
    }

    pub(crate) fn word(&mut self) -> u32 {
        if self.at == N {
            for i in 0..N {
                let x = (self.words[i] & 0x80000000) | (self.words[(i + 1) % N] & 0x7fffffff);
                self.words[i] =
                    self.words[(i + 397) % N] ^ (x >> 1) ^ (0x9908b0df & 0u32.wrapping_sub(x & 1));
            }
            self.at = 0;
        }
        let mut y = self.words[self.at];
        self.at += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c5680;
        y ^= (y << 15) & 0xefc60000;
        y ^ (y >> 18)
    }

    #[allow(dead_code, reason = "some replay targets only draw integer indices")]
    pub(crate) fn random(&mut self) -> f64 {
        let a = self.word() >> 5;
        let b = self.word() >> 6;
        ((u64::from(a) << 26) + u64::from(b)) as f64 / ((1u64 << 53) as f64)
    }

    pub(crate) fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0);
        loop {
            let x = self.word() >> n.leading_zeros();
            if x < n {
                return x;
            }
        }
    }
}
