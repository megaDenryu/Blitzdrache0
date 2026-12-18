//! @explain 巻きひげの絵。

#[path = "巻きひげ/巻きひげdef.rs"]
mod 巻きひげdef;

#[path = "巻きひげ/巻き数def.rs"]
mod 巻き数def;

pub use 巻きひげdef::巻きひげ;
pub use 巻き数def::巻き数;
