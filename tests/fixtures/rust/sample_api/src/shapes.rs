/// A point.
#[derive(Debug, Clone, PartialEq)]
pub struct Point<T: Copy = f64> {
    pub x: T,
    pub z: Option<T>,
    y: T,
}

impl<T: Copy> Point<T> {
    pub const ORIGIN_NAME: &'static str = "o";

    pub fn new(x: T, y: T) -> Self {
        Point { x, z: None, y }
    }

    pub fn old<U>(&self, _u: U) -> U
    where
        U: Clone + Default,
    {
        _u
    }

    pub async fn fetch(&mut self) -> Result<(), String> {
        Ok(())
    }

    pub unsafe fn raw(&self) {}
}

#[non_exhaustive]
pub enum Kind {
    A,
    B(u8),
    C { v: i32 },
}

#[derive(Debug)]
pub struct Tuple(pub i32, u8);
