//! @explain 欄の値の記述の置き換えError: 欄の値の記述へ下限か上限を設定できない理由。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{コンポーネントの欄の値Kind, 有限の実数の生成Error, 範囲の端の数};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 欄の値の記述の置き換えError {
    /// @explain 下限と上限の両方を持ち、下限が上限を超える。丸め誤差を許さずに比べる。
    下限が上限を超える,
    既定値が範囲の外,
    /// @explain 範囲を持たない種類(選択肢・文)の欄に、範囲を設定しようとした。
    範囲を持たない種類(コンポーネントの欄の値Kind),
    /// @explain 長さか角度の範囲の端が有限でない。
    範囲の端が有限でない(有限の実数の生成Error),
    /// @explain 範囲の端に付けた単位が、欄の値の種類に合わない(長さにメートル以外・角度に度とラジアン以外・番号に単位)。
    範囲の端の単位が合わない {
        端: 範囲の端の数,
        欄の種類: コンポーネントの欄の値Kind,
    },
    番号の範囲の端が負である(i32),
}

impl M不変Data for 欄の値の記述の置き換えError {}
impl MValueObject for 欄の値の記述の置き換えError {}

impl fmt::Display for 欄の値の記述の置き換えError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::下限が上限を超える => write!(f, "欄の範囲の下限が上限を超える"),
            Self::既定値が範囲の外 => write!(f, "欄の既定値が範囲の外にある"),
            Self::範囲を持たない種類(種類) => write!(f, "{種類:?} の欄は範囲を持たない"),
            Self::範囲の端が有限でない(理由) => write!(f, "範囲の端: {理由}"),
            Self::範囲の端の単位が合わない { 端, 欄の種類 } => write!(f, "{欄の種類:?} の欄の範囲の端に {端} は書けない。長さの端はメートル、角度の端は度かラジアンを付け、番号の端は単位を付けない整数で書く"),
            Self::番号の範囲の端が負である(数) => write!(f, "番号の欄の範囲の端 {数} が負である"),
        }
    }
}

impl std::error::Error for 欄の値の記述の置き換えError {}
