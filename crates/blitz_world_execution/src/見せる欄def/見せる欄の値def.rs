//! 見せる欄の値。単位と意味を型で持つ数1つか、選択肢か、表示だけの文である。

#[path = "見せる欄の値def/見せる選択肢def.rs"]
mod 見せる選択肢def;
#[path = "見せる欄の値def/見せる選択肢の生成errordef.rs"]
mod 見せる選択肢の生成errordef;
#[path = "見せる欄の値def/見せる番号def.rs"]
mod 見せる番号def;

pub use 見せる選択肢def::見せる選択肢;
pub use 見せる選択肢の生成errordef::見せる選択肢の生成Error;
pub use 見せる番号def::見せる番号;

use blitz_math::{ラジアン, 大域メートル};

/// 見せる欄の値。利用者へ見せる単位への変換は、受け取る側が行う。
#[derive(Debug, Clone, PartialEq)]
pub enum 見せる欄の値 {
    /// 長さ。単位はメートルであり、世界の位置の成分も同じ精度で運ぶ。
    長さ(大域メートル),
    /// 角度。型はラジアンであり、利用者へは度で見せる。
    角度(ラジアン),
    /// 0から始まる番号。
    番号(見せる番号),
    /// 今の名前と、選べる名前の並び。
    選択肢(見せる選択肢),
    /// 表示だけの文。
    文(String),
}

impl blitz_design::M不変Data for 見せる欄の値 {}
impl blitz_design::MValueObject for 見せる欄の値 {}
