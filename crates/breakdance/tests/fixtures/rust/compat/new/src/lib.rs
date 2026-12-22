pub fn widen_mut(_x: &u32) {}
pub fn widen_send(_f: Box<dyn Fn()>) {}
pub fn tighten_shared(_x: &mut u32) {}
pub fn lose_send(_f: Box<dyn Fn() + Send>) {}
pub fn narrow_lifetime<'a>(_s: &'a str) -> &'static str { "" }
pub fn widen_lifetime<'a>() -> &'a str { "" }
pub fn opaque_range() -> std::ops::Range<u16> { 0..1 }
pub fn opaque_vec() -> Vec<u32> { vec![] }
pub fn renamed_to() {}
pub use self::renamed_to as renamed;
pub struct MovedTo { pub kept: u8 }
pub use self::MovedTo as Moved;
pub static FLIP: u32 = 1;
pub const REVERSE: u32 = 1;
pub const BUMP: u32 = 2;
pub trait Named {
    fn label(&self, x: &str) -> &'static str;
    fn set(&self, v: &u32);
}
pub fn narrow_str() -> &'static str { "" }
pub fn lifetime_and_type<T>() -> &'static str { "" }
pub struct RecvM;
impl RecvM { pub fn m(&self) {} }
pub struct RecvB;
impl RecvB { pub fn m(&mut self) {} }
pub trait Recv { fn rm(&self); }
pub unsafe trait UT {}
