pub struct G7<const N: usize>;
pub trait AssocBound { type T: Clone; }
#[non_exhaustive]
pub struct NonExhRemoved { pub a: u8 }
pub trait DefaultAdded { fn m(&self); }
pub const VALUE: u32 = 1;
pub struct Assoc;
impl Assoc { pub const GONE: u32 = 1; pub const KEEP: u32 = 2; }
