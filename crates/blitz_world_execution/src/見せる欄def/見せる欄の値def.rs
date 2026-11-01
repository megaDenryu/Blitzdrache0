//! 見せる欄の値。単位と意味を型で持つ数1つか、選択肢か、表示だけの文である。

#[path = "見せる欄の値def/見せる番号def.rs"]
mod 見せる番号def;
#[path = "見せる欄の値def/見せる選択肢def.rs"]
mod 見せる選択肢def;
#[path = "見せる欄の値def/見せる選択肢の生成errordef.rs"]
mod 見せる選択肢の生成errordef;

pub use 見せる番号def::見せる番号;
pub use 見せる選択肢def::見せる選択肢;
pub use 見せる選択肢の生成errordef::見せる選択肢の生成Error;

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

impl 見せる欄の値 {
    /// 2つの値が同じ種類(列挙子)かを返す。中身は比べない。書き込みの値が欄の種類と合うかの確かめに使う。
    pub fn 同じ種類か(&self, 他: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(他)
    }

    /// 長さの値なら中身を、そうでなければ `None` を返す。
    pub fn to長さ(&self) -> Option<大域メートル> {
        match self {
            Self::長さ(長さ) => Some(*長さ),
            Self::角度(_) | Self::番号(_) | Self::選択肢(_) | Self::文(_) => None,
        }
    }

    /// 角度の値なら中身を、そうでなければ `None` を返す。
    pub fn to角度(&self) -> Option<ラジアン> {
        match self {
            Self::角度(角度) => Some(*角度),
            Self::長さ(_) | Self::番号(_) | Self::選択肢(_) | Self::文(_) => None,
        }
    }

    /// 番号の値なら中身を、そうでなければ `None` を返す。
    pub fn to番号(&self) -> Option<見せる番号> {
        match self {
            Self::番号(番号) => Some(*番号),
            Self::長さ(_) | Self::角度(_) | Self::選択肢(_) | Self::文(_) => None,
        }
    }

    /// 選択肢の値なら中身を貸し、そうでなければ `None` を返す。
    pub fn to選択肢(&self) -> Option<&見せる選択肢> {
        match self {
            Self::選択肢(選択肢) => Some(選択肢),
            Self::長さ(_) | Self::角度(_) | Self::番号(_) | Self::文(_) => None,
        }
    }

    /// 文の値なら中身を貸し、そうでなければ `None` を返す。
    pub fn to文(&self) -> Option<&str> {
        match self {
            Self::文(文) => Some(文),
            Self::長さ(_) | Self::角度(_) | Self::番号(_) | Self::選択肢(_) => None,
        }
    }
}
