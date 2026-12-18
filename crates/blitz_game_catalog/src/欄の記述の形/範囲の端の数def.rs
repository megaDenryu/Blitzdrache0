//! @explain @purpose 範囲の端の数: derive の属性に書いた、欄の範囲の下限か上限の数と、その数に付けた単位。
//! 範囲は目録に載る正本なので、角度の欄を度のつもりでラジアンの裸の数で書く取り違えを防ぐため、長さと角度の端には単位を書かせる。番号の端は単位を付けない整数で書く。
//! 属性を読む手続きマクロは欄の型を知らないので、どの種類の欄へ設定するかと、単位が欄の値の種類に合うかは `欄の値の記述` が決める。度からラジアンへ変えるのはここである。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{コンポーネントの欄の値Kind, コンポーネントの欄の番号, コンポーネントの欄の角度, コンポーネントの欄の長さ, 欄の値の記述の置き換えError};

/// @explain 範囲の端の数とは、derive の属性に書いた範囲の下限か上限の数と、その数に付けた単位のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 範囲の端の数 {
    /// @contract 単位を付けずに書いた整数。番号の欄の端にだけ指定できる。
    単位の無い整数(i32),
    /// @contract メートルを付けて書いた数。長さの欄の端にだけ指定できる。
    メートル(f64),
    /// @contract 度を付けて書いた数。角度の欄の端にだけ指定できる。
    度(f64),
    /// @contract ラジアンを付けて書いた数。角度の欄の端にだけ指定できる。
    ラジアン(f64),
}

impl M不変Data for 範囲の端の数 {}
impl MValueObject for 範囲の端の数 {}

impl 範囲の端の数 {
    // @explain @contract 長さの欄の範囲の端として読む。メートルを付けた数だけを受ける。
    pub(crate) fn try_intoコンポーネントの欄の長さ(self) -> Result<コンポーネントの欄の長さ, 欄の値の記述の置き換えError> {
        match self {
            Self::メートル(メートル) => コンポーネントの欄の長さ::try_fromメートル(メートル).map_err(欄の値の記述の置き換えError::範囲の端が有限でない),
            Self::単位の無い整数(_) | Self::度(_) | Self::ラジアン(_) => Err(self.to単位が合わないerror(コンポーネントの欄の値Kind::長さ)),
        }
    }

    // @explain 角度の欄の範囲の端として読む。度を付けた数はラジアンへ変え、ラジアンを付けた数はそのまま受ける。
    pub(crate) fn try_intoコンポーネントの欄の角度(self) -> Result<コンポーネントの欄の角度, 欄の値の記述の置き換えError> {
        let ラジアン = match self {
            Self::度(度) => 度.to_radians(),
            Self::ラジアン(ラジアン) => ラジアン,
            Self::単位の無い整数(_) | Self::メートル(_) => return Err(self.to単位が合わないerror(コンポーネントの欄の値Kind::角度)),
        };
        コンポーネントの欄の角度::try_fromラジアン(ラジアン).map_err(欄の値の記述の置き換えError::範囲の端が有限でない)
    }

    // @explain @contract 番号の欄の範囲の端として読む。単位を付けない0以上の整数だけを受ける。
    pub(crate) fn try_intoコンポーネントの欄の番号(self) -> Result<コンポーネントの欄の番号, 欄の値の記述の置き換えError> {
        match self {
            Self::単位の無い整数(整数) => u32::try_from(整数).map(コンポーネントの欄の番号::from番号).map_err(|_| 欄の値の記述の置き換えError::番号の範囲の端が負である(整数)),
            Self::メートル(_) | Self::度(_) | Self::ラジアン(_) => Err(self.to単位が合わないerror(コンポーネントの欄の値Kind::番号)),
        }
    }

    // @explain この端を、単位が合わない種類の欄へ設定しようとしたエラー。
    fn to単位が合わないerror(&self, 欄の種類: コンポーネントの欄の値Kind) -> 欄の値の記述の置き換えError {
        欄の値の記述の置き換えError::範囲の端の単位が合わない { 端: *self, 欄の種類 }
    }
}

impl fmt::Display for 範囲の端の数 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::単位の無い整数(整数) => write!(f, "{整数}"),
            Self::メートル(数) => write!(f, "{数}メートル"),
            Self::度(数) => write!(f, "{数}度"),
            Self::ラジアン(数) => write!(f, "{数}ラジアン"),
        }
    }
}
