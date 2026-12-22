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
pub struct GS<U>(pub U);
pub struct GT<T>(pub Vec<T>);
pub const SIX: u32 = 2 * 3;
pub const SEVEN: u32 = 7;
pub const EXPR: u32 = 2 * 4;
pub mod sub22 { pub struct MovedS { pub a: u8 } }
pub use self::sub22::MovedS;
pub mod sub23 { pub struct MovedBare; }
pub type AP = Vec<u32>;
pub type AQ = Vec<u64>;
pub fn boxed() -> Box<dyn Fn() + 'static> { Box::new(|| {}) }
pub fn boxed_other() -> Box<dyn Fn(u8)> { Box::new(|_| {}) }
pub struct Ctor;
impl Ctor { pub fn new() -> Self { Ctor } }
pub struct Marker;
pub struct Maker;
impl Maker { pub fn make() -> Self { Maker } }
pub enum Disc { A = 0, B = 1 }
pub enum DiscShift { A = 1, B = 2 }
pub mod nb {
    pub mod inl { pub struct Item; pub struct Dropped; }
    #[doc(inline)]
    pub use self::inl::Item;
}
pub const GREET: &'static str = "hi";
pub const GREET_BYTES: &'static [u8] = b"hi";
pub struct SelfP;
impl SelfP {
    pub fn same(&self, _o: &Self) {}
    pub fn other(&self, _o: &SelfQ) {}
}
pub struct SelfQ;
pub fn unsz<T: ?Sized>(_x: &T) {}
pub fn resized<T>(_x: &T) {}
pub mod nb2 {
    pub mod gl { pub struct G1; pub struct G2; }
    pub use self::gl::*;
    pub mod gl3 { pub struct H1; }
    pub use self::gl3::*;
    pub mod newmod { pub fn inner() {} }
    pub use self::newmod as oldmod;
    pub mod newgone { pub fn lost() {} }
}
