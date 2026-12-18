//! @contract 回転のラグランジュ乗数の生成で拒む非有限の入力と計算結果。

use blitz_math::単位の量の生成Error;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 回転のラグランジュ乗数の生成Error {
    #[error("回転のラグランジュ乗数は有限値でなければならない: {0}")]
    単位の量(#[from] 単位の量の生成Error),
}
