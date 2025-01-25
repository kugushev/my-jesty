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

pub struct SimpleRng {
    state: i32,
}

impl SimpleRng {
    // Create a new RNG with a given seed
    pub fn new(seed: i32) -> Self {
        Self { state: seed }
    }

    // Generate the next random number
    pub fn next(&mut self) -> i32 {
        // XOR-Shift Algorithm
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state & i32::MAX
    }
}
