//! @explain @contract 注意して見るものとは、`cargo xtask conform` が終了コードを変えずに表示する、行数か型の分量の健康診断の1件のことである。
//! B判定以上のファイルと型、宣言的データリテラルの記録があるファイル、経過観察の記録が指す先の無いものの3通りがある。違反の一覧には入れない。

use std::fmt;

use super::並び順の鍵def::並び順の鍵;
use super::参照先のない記録def::参照先のない記録;
use super::型の分量の注意def::型の分量の注意;
use super::行数の注意def::行数の注意;
use crate::conform::記録の状態def::記録の状態Kind;

pub enum 注意して見るもの {
    行数(行数の注意),
    型の分量(型の分量の注意),
    参照先のない記録(参照先のない記録),
}

impl 注意して見るもの {
    /// @explain @contract 記録の状態Kind。参照先のない記録は、状態を持たない。
    pub const fn 状態kind(&self) -> Option<記録の状態Kind> {
        match self {
            Self::行数(注意) => Some(注意.状態kind()),
            Self::型の分量(注意) => Some(注意.状態kind()),
            Self::参照先のない記録(_) => None,
        }
    }

    /// @explain @purpose 行数の健康診断の1件か。型の分量の健康診断の1件ならfalseである。絞ったときの要約を、行数と型の分量に分けて数えるために使う。
    pub const fn 行数の項目か(&self) -> bool {
        match self {
            Self::行数(_) => true,
            Self::型の分量(_) => false,
            Self::参照先のない記録(記録) => 記録.行数の記録か(),
        }
    }

    pub fn 並び順の鍵(&self) -> 並び順の鍵 {
        match self {
            Self::行数(注意) => 注意.並び順の鍵(),
            Self::型の分量(注意) => 注意.並び順の鍵(),
            Self::参照先のない記録(注意) => 注意.並び順の鍵(),
        }
    }
}

impl fmt::Display for 注意して見るもの {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::行数(注意) => fmt::Display::fmt(注意, f),
            Self::型の分量(注意) => fmt::Display::fmt(注意, f),
            Self::参照先のない記録(注意) => fmt::Display::fmt(注意, f),
        }
    }
}
