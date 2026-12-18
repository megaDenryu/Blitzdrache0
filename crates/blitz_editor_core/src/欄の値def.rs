//! @explain @purpose 欄の値: インスペクターの1つの欄が持つ値。層4は選択肢で部品を選ぶ(文字列は文字の欄、数は単位を添えた数の欄)。
//! 選択肢が単位を表すのは、この層が単位の型(blitz_math)を知らず、層4が単位の表記を欄へ添えるためである。番号と選択肢は単位を持たず、番号は数の欄へ、選択肢は選ぶ部品へ、層4が描く。色は赤・緑・青の成分を持ち、層4が色の見本と3つの数の欄で描く。

use blitz_design::{MValueObject, M不変Data};

use crate::{欄の数値, 欄の番号, 欄の色, 欄の選択肢};

#[derive(Debug, Clone, PartialEq)]
pub enum 欄の値 {
    /// @explain 文字の欄に出す文字列。
    文字列(String),
    メートル(欄の数値),
    度(欄の数値),
    倍率(欄の数値),
    /// @explain List の中の位置を指す、0から始まる番号。
    番号(欄の番号),
    選択肢(欄の選択肢),
    /// @explain 赤・緑・青の成分を持つ色(不透明度は持たない)。
    色(欄の色),
}

impl M不変Data for 欄の値 {}
impl MValueObject for 欄の値 {}

impl 欄の値 {
    pub fn as文字列(&self) -> Option<&str> {
        match self {
            Self::文字列(文字列) => Some(文字列),
            Self::メートル(_) | Self::度(_) | Self::倍率(_) | Self::番号(_) | Self::選択肢(_) | Self::色(_) => None,
        }
    }

    pub fn as番号(&self) -> Option<欄の番号> {
        match self {
            Self::番号(番号) => Some(*番号),
            Self::文字列(_) | Self::メートル(_) | Self::度(_) | Self::倍率(_) | Self::選択肢(_) | Self::色(_) => None,
        }
    }

    pub fn as倍率(&self) -> Option<欄の数値> {
        match self {
            Self::倍率(数) => Some(*数),
            Self::文字列(_) | Self::メートル(_) | Self::度(_) | Self::番号(_) | Self::選択肢(_) | Self::色(_) => None,
        }
    }

    pub fn asメートル(&self) -> Option<欄の数値> {
        match self {
            Self::メートル(数) => Some(*数),
            Self::文字列(_) | Self::度(_) | Self::倍率(_) | Self::番号(_) | Self::選択肢(_) | Self::色(_) => None,
        }
    }

    pub fn as度(&self) -> Option<欄の数値> {
        match self {
            Self::度(数) => Some(*数),
            Self::文字列(_) | Self::メートル(_) | Self::倍率(_) | Self::番号(_) | Self::選択肢(_) | Self::色(_) => None,
        }
    }

    pub fn as選択肢(&self) -> Option<&欄の選択肢> {
        match self {
            Self::選択肢(選択) => Some(選択),
            Self::文字列(_) | Self::メートル(_) | Self::度(_) | Self::倍率(_) | Self::番号(_) | Self::色(_) => None,
        }
    }

    pub fn as色(&self) -> Option<欄の色> {
        match self {
            Self::色(色) => Some(*色),
            Self::文字列(_) | Self::メートル(_) | Self::度(_) | Self::倍率(_) | Self::番号(_) | Self::選択肢(_) => None,
        }
    }
}
