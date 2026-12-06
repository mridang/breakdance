//! Sample crate.

use std::fmt::Debug;

pub mod shapes;

pub trait Shape: Debug {
    type Out;
    const N: usize = 3;
    fn area(&self) -> f64;
    fn name(&self) -> String {
        String::new()
    }
}

impl Shape for shapes::Tuple {
    type Out = ();
    fn area(&self) -> f64 {
        0.0
    }
}

pub type Alias<T> = Vec<T>;

pub const MAX: u32 = 10;

pub static NAME: &str = "n";

pub union U {
    pub a: u32,
    pub b: f32,
}

#[repr(u8)]
pub enum Repr {
    X = 1,
    Y = 2,
}

pub fn generic<'a, T, const N: usize>(
    a: &'a [T; N],
    f: impl Fn(&T) -> bool,
) -> Box<dyn Iterator<Item = &'a T> + 'a>
where
    T: 'a,
{
    drop(f);
    Box::new(a.iter())
}

pub fn from_macro() {}

pub fn leaks() -> private::Hidden {
    private::Hidden
}

mod private {
    pub struct Hidden;
}

#[macro_export]
macro_rules! mk {
    ($x:expr) => {
        $x
    };
}
