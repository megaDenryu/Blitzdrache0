//! 欄の値の記述の置き換えError: 欄の値の記述へ下限か上限を置けない理由。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{コンポーネントの欄の値Kind, 有限の実数の生成Error};

/// 欄の値の記述の置き換えErrorとは、欄の値の記述へ下限か上限を置いた記述を作れない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 欄の値の記述の置き換えError {
    /// 既定値が下限と上限の間に無い。下限が上限を超えるときもこれに当たる。
    既定値が範囲の外,
    /// 範囲を持たない種類(選択肢・文)の欄に、範囲を置こうとした。
    範囲を持たない種類(コンポーネントの欄の値Kind),
    /// 長さか角度の範囲の端が有限でない。
    範囲の端が有限でない(有限の実数の生成Error),
    /// 番号の範囲の端が整数でない。
    番号の範囲の端が整数でない(f64),
    /// 番号の範囲の端が負の整数である。
    番号の範囲の端が負である(i32),
}

impl M不変Data for 欄の値の記述の置き換えError {}
impl MValueObject for 欄の値の記述の置き換えError {}

impl fmt::Display for 欄の値の記述の置き換えError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::既定値が範囲の外 => write!(f, "欄の既定値が下限と上限の間に無い"),
            Self::範囲を持たない種類(種類) => write!(f, "{種類:?} の欄は範囲を持たない"),
            Self::範囲の端が有限でない(理由) => write!(f, "範囲の端: {理由}"),
            Self::番号の範囲の端が整数でない(数) => write!(f, "番号の欄の範囲の端 {数} が整数でない"),
            Self::番号の範囲の端が負である(数) => write!(f, "番号の欄の範囲の端 {数} が負である"),
        }
    }
}

impl std::error::Error for 欄の値の記述の置き換えError {}
