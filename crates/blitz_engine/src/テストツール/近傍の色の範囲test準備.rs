//! @explain 近傍の色の範囲の回帰テストが共有する準備。固定の近傍の色と、その範囲を作る。

#![allow(clippy::unwrap_used)]

use crate::時間再構成::{線形色, 近傍の色の範囲};

pub(crate) fn 近傍() -> Vec<線形色> {
    vec![線形色::try_new(0.2, 0.5, 1.0).unwrap(), 線形色::try_new(0.4, 0.1, 2.0).unwrap(), 線形色::try_new(0.3, 0.9, 1.5).unwrap()]
}

pub(crate) fn 範囲() -> 近傍の色の範囲 {
    近傍の色の範囲::try_from近傍(&近傍()).unwrap()
}
