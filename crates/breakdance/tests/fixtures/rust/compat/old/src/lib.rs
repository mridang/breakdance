pub fn widen_mut(_x: &mut u32) {}
pub fn widen_send(_f: Box<dyn Fn() + Send>) {}
pub fn tighten_shared(_x: &u32) {}
pub fn lose_send(_f: Box<dyn Fn()>) {}
pub fn narrow_lifetime<'a>(_s: &'a str) -> &'a str { "" }
pub fn widen_lifetime() -> &'static str { "" }
pub fn opaque_range() -> impl Iterator<Item = u16> { 0..1u16 }
pub fn opaque_vec() -> impl Iterator<Item = u32> { vec![1u32].into_iter() }
pub fn renamed() {}
pub struct Moved { pub kept: u8, pub gone: u8 }
pub const FLIP: u32 = 1;
pub static REVERSE: u32 = 1;
pub const BUMP: u32 = 1;
pub trait Named {
    fn label<'a>(&self, x: &'a str) -> &'a str;
    fn set(&self, v: &mut u32);
}
pub fn narrow_str<'a>() -> &'a str { "" }
pub fn lifetime_and_type<'a>() -> &'a str { "" }
pub struct RecvM;
impl RecvM { pub fn m(&mut self) {} }
pub struct RecvB;
impl RecvB { pub fn m(&self) {} }
pub trait Recv { fn rm(&mut self); }
pub trait UT {}
pub struct GS<T>(pub T);
pub struct GT<T>(pub T);
pub const SIX: u32 = 6;
pub const SEVEN: u32 = 6;
pub const EXPR: u32 = 2 * 3;
pub struct MovedS { pub a: u8 }
pub struct GoneS;
pub struct MovedBare;
pub type AP<T> = Vec<T>;
pub type AQ = Vec<u32>;
pub fn boxed() -> Box<dyn Fn()> { Box::new(|| {}) }
pub fn boxed_other() -> Box<dyn Fn()> { Box::new(|| {}) }
pub struct Ctor;
impl Ctor { pub fn new() -> Ctor { Ctor } }
pub struct Marker;
pub struct Maker;
impl Maker { pub fn make() -> Marker { Marker } }
pub enum Disc { A, B }
pub enum DiscShift { A, B }
pub mod nb {
    pub mod inl { pub struct Item; pub struct Dropped; }
    pub use self::inl::Item;
    pub use self::inl::Dropped;
}
pub const GREET: &str = "hi";
pub const GREET_BYTES: &str = "hi";
pub struct SelfP;
impl SelfP {
    pub fn same(&self, _o: &SelfP) {}
    pub fn other(&self, _o: &SelfP) {}
}
pub struct SelfQ;
pub fn unsz<T>(_x: &T) {}
pub fn resized<T: ?Sized>(_x: &T) {}
pub mod nb2 {
    pub mod gl { pub struct G1; pub struct G2; }
    pub use self::gl::G1;
    pub use self::gl::G2;
    pub mod gl3 { pub struct H1; pub struct H2; }
    pub use self::gl3::H1;
    pub use self::gl3::H2;
    pub mod oldmod { pub fn inner() {} }
    pub mod oldgone { pub fn lost() {} }
}
