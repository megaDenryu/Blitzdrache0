//! @purpose @explain 明るさの圧縮の回帰テストが共有する準備。灰色の色と1画素と背景の色と露出を作る。

#![allow(clippy::unwrap_used)]

use crate::明るさの圧縮::{圧縮前の画素, 最終露出倍率, 表示の線形色};
use crate::時間再構成::{線形色, 覆いの割合};

pub(crate) fn 灰色(値: f32) -> 線形色 {
    線形色::try_new(値, 値, 値).unwrap()
}

pub(crate) fn 画素(色: f32, 割合: f32) -> 圧縮前の画素 {
    圧縮前の画素::new(灰色(色), 覆いの割合::try_new(割合).unwrap())
}

pub(crate) fn 背景() -> 表示の線形色 {
    表示の線形色::try_from成分([0.2, 0.0, 1.0]).unwrap()
}

pub(crate) fn 露出(値: f32) -> 最終露出倍率 {
    最終露出倍率::try_new(値).unwrap()
}
