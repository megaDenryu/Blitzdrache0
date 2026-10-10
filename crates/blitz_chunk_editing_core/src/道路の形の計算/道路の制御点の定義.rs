//! 道路の制御点: 道路の曲線が通る点。チャンクの北西の角から測った東と南のメートルと、高さのメートルの組で持つ。
//! 保存の形の道路の区画が各成分を単精度で持つため、単精度のメートルで持つ。曲線の計算は倍精度へ広げて行う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 大域メートル};

use super::曲線の点の定義::曲線の点;

/// 道路の制御点とは、道路の曲線が通る点を、チャンクの北西の角から東と南へ測った長さと、高さの組で表したもののことである。どの成分も有限である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 道路の制御点 {
    東へ測った長さ: メートル,
    南へ測った長さ: メートル,
    高さ: メートル,
}

impl M不変Data for 道路の制御点 {}
impl MValueObject for 道路の制御点 {}

impl 道路の制御点 {
    /// どの成分も有限であることを確かめて制御点を作る。
    pub fn try_new(東へ測った長さ: メートル, 南へ測った長さ: メートル, 高さ: メートル) -> Result<Self, 道路の制御点の生成Error> {
        if [東へ測った長さ, 南へ測った長さ, 高さ].iter().any(|成分| !成分.値().is_finite()) {
            return Err(道路の制御点の生成Error::有限でない成分がある);
        }
        Ok(Self {
            東へ測った長さ, 南へ測った長さ, 高さ
        })
    }

    /// チャンクの北西の角から東へ測った長さ。
    pub fn 東へ測った長さ(&self) -> メートル {
        self.東へ測った長さ
    }

    /// チャンクの北西の角から南へ測った長さ。
    pub fn 南へ測った長さ(&self) -> メートル {
        self.南へ測った長さ
    }

    /// 制御点の高さ。
    pub fn 高さ(&self) -> メートル {
        self.高さ
    }

    // 曲線の計算に使う、倍精度へ広げた点。
    pub(super) fn to曲線の点(&self) -> 曲線の点 {
        曲線の点::new(
            大域メートル::fromメートル(self.東へ測った長さ).値(),
            大域メートル::fromメートル(self.高さ).値(),
            大域メートル::fromメートル(self.南へ測った長さ).値(),
        )
    }
}

/// 道路の制御点の失敗とは、渡した成分が制御点として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 道路の制御点の生成Error {
    /// 東・南・高さのどれかが有限でない。
    #[error("道路の制御点の東・南・高さのどれかが有限でない")]
    有限でない成分がある,
}

impl M不変Data for 道路の制御点の生成Error {}
impl MValueObject for 道路の制御点の生成Error {}
