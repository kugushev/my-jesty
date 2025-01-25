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