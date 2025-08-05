use alloc::vec::Vec;
use core::ffi::c_int;
use core::fmt::Debug;

pub trait ThatIsFine {
    fn fine(&self);
}

impl<T, E: Debug> ThatIsFine for Result<T, E> {
    fn fine(&self) {
        if let Err(e) = &self {
            println!("Error suppressed: {:?}", e);
        }
    }
}

pub struct SimpleRand {
    state: c_int,
}

impl SimpleRand {
    // Create a new RNG with a given seed
    pub fn new(seed: c_int) -> Self {
        Self { state: seed }
    }

    // Generate the next random number
    pub fn next(&mut self) -> c_int {
        // XOR-Shift Algorithm
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state & c_int::MAX
    }

    pub fn next_range(&mut self, min_incl: c_int, max_excl: c_int) -> c_int {
        assert!(min_incl <= max_excl);
        (self.next() % (max_excl - min_incl)) + min_incl
    }

    pub fn next_item<'a, T>(&mut self, vec: &'a Vec<T>) -> Option<&'a T> {
        if vec.is_empty() {
            return None;
        }
        let rand_idx = self.next_range(0, vec.len() as i32);
        Some(&vec[rand_idx as usize])
    }

    pub fn next_item_mut<'a, T>(&mut self, vec: &'a mut Vec<T>) -> Option<&'a mut T> {
        if vec.is_empty() {
            return None;
        }
        let rand_idx = self.next_range(0, vec.len() as i32);
        Some(&mut vec[rand_idx as usize])
    }

    pub fn toss_coin(&mut self) -> bool {
        let value = self.next_range(0, 2);
        match value {
            0 => false,
            _ => true,
        }
    }
}
