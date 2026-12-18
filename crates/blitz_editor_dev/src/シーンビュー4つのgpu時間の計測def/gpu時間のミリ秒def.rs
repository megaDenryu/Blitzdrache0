//! @purpose @contract GPU時間のミリ秒: 1フレームのGPU時間をミリ秒で持つ値。有限で負でない値だけを受ける。
//!
//! レンダラーが返す経過ミリ秒は生の浮動小数点である。非数や負の値を受けると、上限との大小の比べが偽になり、上限を超えたフレームが合格に見えるため、この型の生成が1か所で拒む。

use std::cmp::Ordering;

use blitz_design::{MValueObject, M不変Data};
use thiserror::Error;

/// @explain @contract GPU時間のミリ秒とは、1フレームのグラフの積み始めから積み終わりまでのGPUの時間を、有限で負でないミリ秒で持つ値のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct GPU時間のミリ秒 {
    値: f64,
}

impl M不変Data for GPU時間のミリ秒 {}
impl MValueObject for GPU時間のミリ秒 {}

/// @explain GPU時間のミリ秒の生成の失敗とは、渡された値が有限でないか負であることである。
#[derive(Debug, Clone, Copy, PartialEq, Error)]
#[error("GPU時間として受けた値{0}が有限でないか負である")]
pub(super) struct GPU時間のミリ秒の生成Error(f64);

impl M不変Data for GPU時間のミリ秒の生成Error {}
impl MValueObject for GPU時間のミリ秒の生成Error {}

impl GPU時間のミリ秒 {
    /// @external 性能の要求3が1フレームの上限とする時間(1秒に60回描ける時間)。
    pub(super) const 一フレームの上限: Self = Self { 値: 16.7 };

    /// @explain @contract レンダラーが返した経過ミリ秒から作る。有限でないか負なら拒む。
    pub(super) fn try_from経過ミリ秒(経過ミリ秒: f64) -> Result<Self, GPU時間のミリ秒の生成Error> {
        if 経過ミリ秒.is_finite() && 経過ミリ秒 >= 0.0 {
            Ok(Self { 値: 経過ミリ秒 })
        } else {
            Err(GPU時間のミリ秒の生成Error(経過ミリ秒))
        }
    }

    /// @purpose ミリ秒の値。報告の行の書式化だけが読む。
    pub(super) fn ミリ秒(self) -> f64 {
        self.値
    }

    /// @explain @contract 時間の長さを比べる。値は有限なので全順序である。
    pub(super) fn 時間の長さを比べる(&self, 他: &Self) -> Ordering {
        self.値.total_cmp(&他.値)
    }

    /// @explain @contract 1フレームの上限を超えているか。上限ちょうどは超えていない。
    pub(super) fn 上限を超えたか(self) -> bool {
        self.値 > Self::一フレームの上限.値
    }

    /// @purpose 2つの時間の中点。件数が偶数のときの中央値に使う。
    pub(super) fn 中点(self, 他: Self) -> Self {
        Self { 値: (self.値 + 他.値) / 2.0 }
    }
}
