//! 輝度の重み付けの回帰テストが共有する準備。今のフレームの寄与率を作る。

#![allow(clippy::unwrap_used)]

use crate::時間再構成::今のフレームの寄与率;

pub(crate) const 許容: f32 = 1.0e-5;

pub(crate) fn 寄与率(値: f32) -> 今のフレームの寄与率 {
    今のフレームの寄与率::try_new(値).unwrap()
}
