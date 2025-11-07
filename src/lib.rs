pub type HashValue = u64;

#[derive(Debug, Clone)]
pub struct SmallBloom {
    bits: u64,
    mask: u64,
}

impl SmallBloom {
    pub fn new(num_bits: usize) -> Self {
        assert!(num_bits <= 64);
        Self {
            bits: 0,
            mask: (1u64 << num_bits) - 1,
        }
    }

    pub fn insert(&mut self, hash: HashValue) {
        let (i1, i2) = Self::hash_indices(hash, self.mask);
        self.bits |= 1u64 << i1;
        self.bits |= 1u64 << i2;
    }

    pub fn might_contain(&self, hash: HashValue) -> bool {
        let (i1, i2) = Self::hash_indices(hash, self.mask);
        ((self.bits >> i1) & 1) != 0 && ((self.bits >> i2) & 1) != 0
    }

    #[inline]
    fn hash_indices(hash: HashValue, mask: u64) -> (u64, u64) {
        let h1 = hash & mask;
        let h2 = (hash.rotate_left(17) ^ (hash >> 19)) & mask;
        (h1, h2)
    }
}
