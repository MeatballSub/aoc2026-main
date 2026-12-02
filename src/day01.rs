pub mod brian {
    use itertools::Itertools;

    use crate::util::{
        heap::{Heap, Less},
        parse::parse_u32,
    };

    fn solve(input: &[String], less: impl Less<(u32, u32)>) -> u32 {
        let mut heap = Heap::new(less);
        let mut iter = input.iter().map(parse_u32).sorted_unstable();
        let (mut prev, mut count) = (iter.next().unwrap(), 1);
        for val in iter {
            if val != prev {
                heap.push((prev, count));
                (prev, count) = (val, 1);
            } else {
                count += 1;
            }
        }
        heap.push((prev, count));
        heap.into_iter().take(3).map(|(val, _)| val).product()
    }

    pub fn part1(input: &[String]) {
        println!("Brian Part 1: {}", solve(input, |a, b| a.1 > b.1));
    }

    pub fn part2(input: &[String]) {
        println!("Brian Part 2: {}", solve(input, |a, b| a.1 < b.1));
    }
}

pub mod kevin {
    const MAX_SIZE: usize = 3;
    type Entry = (u32, usize);

    struct Threap<F> {
        data: [Option<Entry>; MAX_SIZE],
        len: usize,
        compare: F,
    }

    impl<F: Fn(&Entry, &Entry) -> bool> Threap<F> {
        pub fn new(compare_func: F) -> Self {
            Self {
                data: [None; MAX_SIZE],
                len: 0,
                compare: compare_func,
            }
        }

        fn index_compare(&self, a: usize, b: usize) -> bool {
            (self.compare)(
                self.data[a].as_ref().unwrap(),
                self.data[b].as_ref().unwrap(),
            )
        }

        pub fn push(&mut self, entry: Entry) {
            if self.len < MAX_SIZE {
                let child = self.len;
                self.data[child] = Some(entry);
                self.len += 1;

                if child > 0 {
                    let parent = (child - 1) / 2;
                    if !self.index_compare(parent, child) {
                        self.data.swap(parent, child);
                    }
                }
                return;
            }

            if (self.compare)(self.data[0].as_ref().unwrap(), &entry) {
                self.data[0] = Some(entry);
                let child = if self.index_compare(2, 1) { 2 } else { 1 };
                if !self.index_compare(0, child) {
                    self.data.swap(0, child);
                }
            }
        }

        fn product(&self) -> u32 {
            self.data[..self.len]
                .iter()
                .map(|entry| entry.as_ref().unwrap().0)
                .product()
        }
    }

    fn solve(input: &[String], compare: impl Fn(&Entry, &Entry) -> bool) -> u32 {
        let mut big_vec_counts = vec![0usize; 1_000];
        for id in input {
            let id = id.parse::<usize>().unwrap();
            big_vec_counts[id] += 1;
        }

        let mut heap = Threap::new(compare);
        for (id, count) in big_vec_counts.into_iter().enumerate() {
            if count > 0 {
                heap.push((id as u32, count));
            }
        }

        heap.product()
    }

    pub fn part1(input: &[String]) {
        // A min-heap lets us discard the lowest frequency whenever it exceeds 3.
        println!("Kevin Part 1: {}", solve(input, |a, b| a.1 < b.1));
    }

    pub fn part2(input: &[String]) {
        // A max-heap lets us discard the highest frequency whenever it exceeds 3.
        println!("Kevin Part 2: {}", solve(input, |a, b| a.1 > b.1));
    }
}

pub mod andrew {
    use ahash::HashMap;

    fn parse(input: &str) -> HashMap<u64, u64> {
        let mut map = HashMap::default();

        for line in input.trim_end().lines() {
            *map.entry(line.parse().unwrap()).or_default() += 1;
        }

        map
    }

    fn big_vec(input: &str) -> u64 {
        let mut big_vec = vec![0; 1_000];

        for gizmo in input.trim_end().lines() {
            big_vec[gizmo.parse::<usize>().unwrap()] += 1;
        }

        let mut first = (0, 0);
        let mut second = (0, 0);
        let mut third = (0, 0);

        for (i, count) in big_vec.into_iter().enumerate() {
            if count >= first.1 {
                (first, second, third) = ((i, count), first, second);
            } else if count >= second.1 {
                (second, third) = ((i, count), second);
            } else if count >= third.1 {
                third = (i, count);
            }
        }

        (first.0 * second.0 * third.0) as u64
    }

    fn small_vec(input: &str) -> u64 {
        let mut big_vec = vec![0; 1_000];

        for gizmo in input.trim_end().lines() {
            big_vec[gizmo.parse::<usize>().unwrap()] += 1;
        }

        let mut first = (0, usize::MAX);
        let mut second = (0, usize::MAX);
        let mut third = (0, usize::MAX);

        for (i, count) in big_vec.into_iter().enumerate() {
            if count == 0 {
                continue;
            }

            if count < first.1 {
                (first, second, third) = ((i, count), first, second);
            } else if count < second.1 {
                (second, third) = ((i, count), second);
            } else if count < third.1 {
                third = (i, count);
            }
        }

        (first.0 * second.0 * third.0) as u64
    }

    pub fn part_one(input: &str) -> Option<u64> {
        Some(big_vec(input))
    }

    pub fn part_two(input: &str) -> Option<u64> {
        Some(small_vec(input))
    }

    pub fn part1(input: &[String]) {
        let answer = part_one(&input.join("\n"));
        println!("Andrew Part 1: {}", answer.unwrap());
    }

    pub fn part2(input: &[String]) {
        let answer = part_two(&input.join("\n"));
        println!("Andrew Part 2: {}", answer.unwrap());
    }
}

pub mod man_eating_ape {
    //! Provides fast [`HashSet`] and [`HashMap`] implementations based on a simplified implementation
    //! of the fast [rustc hash algorithm](https://github.com/rust-lang/rustc-hash) also used by
    //! [Firefox](https://nnethercote.github.io/2021/12/08/a-brutally-effective-hash-function-in-rust.html).
    //!
    //! By default, Rust's [`HashMap`] and [`HashSet`] use a [DDoS](https://en.wikipedia.org/wiki/Denial-of-service_attack)
    //! resistant but slower hashing algorithm. [`FxHasher`] is much faster (between 2x and 5x from my
    //! testing).
    use std::collections::{HashMap, HashSet};
    use std::hash::{BuildHasher, Hash, Hasher};

    const K: u64 = 0x517cc1b727220a95;

    /// Type alias for [`HashSet`] using [`FxHasher`].
    pub type FastSet<T> = HashSet<T, BuildFxHasher>;

    /// Type alias for [`HashMap`] using [`FxHasher`].
    pub type FastMap<K, V> = HashMap<K, V, BuildFxHasher>;

    /// Convenience methods to construct a [`FastSet`].
    pub trait FastSetExt<T> {
        #[must_use]
        fn new() -> Self;
        #[must_use]
        fn with_capacity(capacity: usize) -> Self;
        #[must_use]
        fn build<const N: usize>(array: [T; N]) -> Self;
    }

    impl<T: Eq + Hash> FastSetExt<T> for FastSet<T> {
        fn new() -> Self {
            Self::with_hasher(BuildFxHasher)
        }

        fn with_capacity(capacity: usize) -> Self {
            Self::with_capacity_and_hasher(capacity, BuildFxHasher)
        }

        fn build<const N: usize>(array: [T; N]) -> Self {
            Self::from_iter(array)
        }
    }

    /// Convenience methods to construct a [`FastMap`].
    pub trait FastMapExt<K, V> {
        #[must_use]
        fn new() -> Self;
        #[must_use]
        fn with_capacity(capacity: usize) -> Self;
        #[must_use]
        fn build<const N: usize>(array: [(K, V); N]) -> Self;
    }

    impl<K: Eq + Hash, V> FastMapExt<K, V> for FastMap<K, V> {
        fn new() -> Self {
            Self::with_hasher(BuildFxHasher)
        }

        fn with_capacity(capacity: usize) -> Self {
            Self::with_capacity_and_hasher(capacity, BuildFxHasher)
        }

        fn build<const N: usize>(array: [(K, V); N]) -> Self {
            Self::from_iter(array)
        }
    }

    /// If you want an instance of [`FxHasher`] then this has you covered.
    #[derive(Clone, Copy, Default)]
    pub struct BuildFxHasher;

    impl BuildHasher for BuildFxHasher {
        type Hasher = FxHasher;

        #[inline]
        fn build_hasher(&self) -> Self::Hasher {
            FxHasher { hash: 0 }
        }
    }

    /// Simplified implementation. In particular, running on a system with 64-bit `usize` is assumed.
    ///
    /// Check out the [Firefox code](https://searchfox.org/mozilla-central/rev/633345116df55e2d37be9be6555aa739656c5a7d/mfbt/HashFunctions.h#109-153)
    /// for a full description.
    pub struct FxHasher {
        hash: u64,
    }

    impl FxHasher {
        #[inline]
        fn add(&mut self, i: u64) {
            self.hash = (self.hash.rotate_left(5) ^ i).wrapping_mul(K);
        }
    }

    impl Hasher for FxHasher {
        #[inline]
        fn write(&mut self, mut bytes: &[u8]) {
            while let Some((&head, tail)) = bytes.split_first_chunk() {
                self.add(u64::from_ne_bytes(head));
                bytes = tail;
            }
            if let Some((&head, tail)) = bytes.split_first_chunk() {
                self.add(u32::from_ne_bytes(head) as u64);
                bytes = tail;
            }
            if let Some((&head, tail)) = bytes.split_first_chunk() {
                self.add(u16::from_ne_bytes(head) as u64);
                bytes = tail;
            }
            if !bytes.is_empty() {
                self.add(bytes[0] as u64);
            }
        }

        #[inline]
        fn write_u8(&mut self, i: u8) {
            self.add(i as u64);
        }

        #[inline]
        fn write_u16(&mut self, i: u16) {
            self.add(i as u64);
        }

        #[inline]
        fn write_u32(&mut self, i: u32) {
            self.add(i as u64);
        }

        #[inline]
        fn write_u64(&mut self, i: u64) {
            self.add(i);
        }

        #[inline]
        fn write_usize(&mut self, i: usize) {
            self.add(i as u64);
        }

        #[inline]
        fn finish(&self) -> u64 {
            self.hash
        }
    }

    use std::iter::from_fn;

    use std::ops::*;

    pub trait Integer:
        Copy
        + From<u8>
        + PartialOrd
        + Add<Output = Self>
        + BitAnd<Output = Self>
        + BitXor<Output = Self>
        + Div<Output = Self>
        + Mul<Output = Self>
        + Rem<Output = Self>
        + Shl<u32, Output = Self>
        + Shr<u32, Output = Self>
    {
        const ZERO: Self;
        const ONE: Self;
        const TEN: Self;

        #[must_use]
        fn lowest_one(self) -> Option<u32>;
        #[must_use]
        fn minmax(self, rhs: Self) -> (Self, Self);
    }

    pub trait Unsigned: Integer {}

    pub trait Signed: Integer + Neg<Output = Self> {}

    macro_rules! integer {
    ($($t:ty)*) => {
        $(impl Integer for $t {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            const TEN: Self = 10;

            #[inline]
            fn lowest_one(self) -> Option<u32> {
                self.lowest_one()
            }

            #[inline]
            fn minmax(self, rhs: Self) -> (Self, Self) {
                if self < rhs { (self, rhs) } else { (rhs, self) }
            }
        })*
    };
}

    macro_rules! marker_trait {
    ($name:ident for $($t:ty)*) => {
        $(impl $name for $t {})*
    };
}

    integer!(u8 u16 u32 u64 u128 usize i16 i32 i64 i128 isize);
    marker_trait!(Unsigned for u8 u16 u32 u64 u128 usize);
    marker_trait!(Signed for i16 i32 i64 i128 isize);

    const MINUS: u8 = b'-'.wrapping_sub(b'0');

    pub trait ParseByteExt {
        #[must_use]
        fn to_decimal<T: Integer>(self) -> T;
    }

    impl ParseByteExt for u8 {
        #[inline]
        fn to_decimal<T: Integer>(self) -> T {
            T::from(self.wrapping_sub(b'0'))
        }
    }

    pub trait ParseExt {
        #[must_use]
        fn unsigned<T: Unsigned>(&self) -> T;
        #[must_use]
        fn signed<T: Signed>(&self) -> T;
        #[must_use = "Iterators are lazy and do nothing unless consumed"]
        fn iter_unsigned<T: Unsigned>(&self) -> impl Iterator<Item = T>;
        #[must_use = "Iterators are lazy and do nothing unless consumed"]
        fn iter_signed<T: Signed>(&self) -> impl Iterator<Item = T>;
    }

    impl<S: AsRef<str> + ?Sized> ParseExt for S {
        #[inline]
        fn unsigned<T: Unsigned>(&self) -> T {
            let mut bytes = self.as_ref().bytes();
            try_unsigned(&mut bytes).unwrap()
        }

        #[inline]
        fn signed<T: Signed>(&self) -> T {
            let mut bytes = self.as_ref().bytes();
            try_signed(&mut bytes).unwrap()
        }

        #[inline]
        fn iter_unsigned<T: Unsigned>(&self) -> impl Iterator<Item = T> {
            let mut bytes = self.as_ref().bytes();
            from_fn(move || try_unsigned(&mut bytes))
        }

        #[inline]
        fn iter_signed<T: Signed>(&self) -> impl Iterator<Item = T> {
            let mut bytes = self.as_ref().bytes();
            from_fn(move || try_signed(&mut bytes))
        }
    }

    fn try_unsigned<T: Unsigned>(bytes: &mut impl Iterator<Item = u8>) -> Option<T> {
        let mut n = loop {
            let digit = bytes.next()?.to_decimal();
            if digit < 10 {
                break T::from(digit);
            }
        };

        for byte in bytes {
            let digit = byte.to_decimal();
            if digit >= 10 {
                break;
            }
            n = T::TEN * n + T::from(digit);
        }

        Some(n)
    }

    fn try_signed<T: Signed>(bytes: &mut impl Iterator<Item = u8>) -> Option<T> {
        let (mut n, negative) = loop {
            let digit = bytes.next()?.to_decimal();
            if digit == MINUS {
                break (T::ZERO, true);
            }
            if digit < 10 {
                break (T::from(digit), false);
            }
        };

        for byte in bytes {
            let digit = byte.to_decimal();
            if digit >= 10 {
                break;
            }
            n = T::TEN * n + T::from(digit);
        }

        Some(if negative { -n } else { n })
    }

    type Input = Vec<(u32, u32)>;

    pub fn parse(input: &str) -> Input {
        let mut frequency = FastMap::with_capacity(500);
        input
            .iter_unsigned()
            .for_each(|id| *frequency.entry(id).or_insert(0) += 1);

        let mut pairs: Vec<_> = frequency.into_iter().collect();
        pairs.sort_unstable_by_key(|&(_, count)| count);
        pairs
    }

    pub fn part1_orig(input: &Input) -> u32 {
        input.iter().rev().take(3).map(|(id, _)| id).product()
    }

    pub fn part2_orig(input: &Input) -> u32 {
        input.iter().take(3).map(|(id, _)| id).product()
    }

    pub fn part1(input: &[String]) {
        let parsed_input = parse(&input.join("\n"));
        let answer = part1_orig(&parsed_input);
        println!("ManEatingApe Part 1: {}", answer);
    }

    pub fn part2(input: &[String]) {
        let parsed_input = parse(&input.join("\n"));
        let answer = part2_orig(&parsed_input);
        println!("ManEatingApe Part 2: {}", answer);
    }
}
