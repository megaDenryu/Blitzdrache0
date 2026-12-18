//! @explain @purpose 箱の要素の役: 箱の頂点と面が持つ役の値。箱の中の位置を、分割数によらない既約分数の比で表す。
//! 分割数を変えても同じ意味の要素が同じ役(したがって同じ識別子)を保つために、大きさ(幅・奥行き・高さ)も分割数も役に入れない。

#[path = "箱の要素の役/既約分数def.rs"]
mod 既約分数def;
#[path = "箱の要素の役/既約分数の区間def.rs"]
mod 既約分数の区間def;
#[path = "箱の要素の役/既約分数の生成error.rs"]
mod 既約分数の生成error;
#[path = "箱の要素の役/箱の面のマス目def.rs"]
mod 箱の面のマス目def;
#[path = "箱の要素の役/箱の面の向きdef.rs"]
mod 箱の面の向きdef;
#[path = "箱の要素の役/箱の頂点の位置def.rs"]
mod 箱の頂点の位置def;

pub use 既約分数def::既約分数;
pub use 既約分数の区間def::既約分数の区間;
pub use 既約分数の生成error::既約分数の生成Error;
pub use 箱の面のマス目def::箱の面のマス目;
pub use 箱の面の向きdef::箱の面の向き;
pub use 箱の頂点の位置def::箱の頂点の位置;
