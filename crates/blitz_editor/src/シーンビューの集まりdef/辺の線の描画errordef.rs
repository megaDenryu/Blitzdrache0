//! 辺の線の描画Error: モデルの辺の線が、重ね描きの1フレームの容量の残りに収まらず、1本も描画できなかったこと。
//! 理由は利用者へ見せる日本語の文であり、層6がお知らせ欄の失敗のお知らせにする。

use blitz_design::{MValueObject, M不変Data};
use thiserror::Error;

/// 辺の線の描画Errorとは、モデルの辺の線が、重ね描きの1フレームの容量の残りに収まらず、1本も描画しなかったことである。一部の辺だけを描画すると、描画していない辺が存在しないと誤認されるため、全部描画するか1本も描画しないかのどちらかにする。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("モデルの辺の線{線の数}本が重ね描きの1フレームの容量の残りに収まらないため、辺の線を1本も描画しなかった(一部の辺だけを描画すると、描画していない辺が存在しないと誤認されるため)")]
pub(crate) struct 辺の線の描画Error {
    線の数: usize,
}

impl M不変Data for 辺の線の描画Error {}
impl MValueObject for 辺の線の描画Error {}

impl 辺の線の描画Error {
    /// 描画できなかった辺の線の本数から作る。
    pub(super) fn new(線の数: usize) -> Self {
        Self { 線の数 }
    }
}
