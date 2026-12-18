//! @contract レンダラーへ渡す幾何の入力。1つの詳細段のメッシュと、詳細段の昇順に並べたその列の2つを持つ。
//! 列は要素の型を前提に非空を保つため、同じ木の下へ置く。

#[path = "詳細段のメッシュ/list.rs"]
mod list;
#[path = "詳細段のメッシュ/material.rs"]
mod material;

pub use list::詳細段メッシュ列;
pub use material::メッシュ素材;
