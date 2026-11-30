//! 下限つきの測り。

use blitz_design::{M不変Data, M観測結果};

/// 測りの単位とは、測った値と下限の単位のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 測りの単位 {
    /// 論理画素。
    論理画素,
    /// 単位の無い比。
    単位なしの比,
}

/// 測りKindとは、測りが何を測ったかの種類のことである。どの種類も、測った値が大きいほど良く、下限を割ると条件を破る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 測りKind {
    /// 文字の矩形と二重線の内の線の縁の隙間。線の太さを含めた距離である。
    文字と線の隙間,
    /// 文字の矩形の、境界の内側への余裕。負なら文字が境界からはみ出している。
    文字の収まりの余裕,
    /// 文字の色とその下の塗りの色の明るさの比。
    文字と塗りの明るさの比,
}

impl 測りKind {
    /// 測った値と下限の単位。
    pub const fn 単位(&self) -> 測りの単位 {
        match self {
            Self::文字と線の隙間 | Self::文字の収まりの余裕 => 測りの単位::論理画素,
            Self::文字と塗りの明るさの比 => 測りの単位::単位なしの比,
        }
    }
}

/// 下限つきの測りとは、何を測ったかの種類と、測った値と、その値が割ってはならない下限の組のことである。カタログの表示と注記にだけ使い、装飾の計算へ戻さない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 下限つきの測り {
    種類: 測りKind,
    測った値: f64,
    下限: f64,
}

impl M不変Data for 下限つきの測り {}
impl M観測結果 for 下限つきの測り {}

impl 下限つきの測り {
    /// 種類と測った値と下限から作る。測りのモジュールの中だけが作る。
    pub(super) const fn from種類と測った値と下限(種類: 測りKind, 測った値: f64, 下限: f64) -> Self {
        Self { 種類, 測った値, 下限 }
    }

    /// 何を測ったかの種類。
    pub const fn 種類(&self) -> 測りKind {
        self.種類
    }

    /// 測った値。単位は種類が答える。
    pub const fn 測った値(&self) -> f64 {
        self.測った値
    }

    /// 測った値が割ってはならない下限。
    pub const fn 下限(&self) -> f64 {
        self.下限
    }

    /// 測った値が下限を割っているか。
    pub fn 下限を割っているか(&self) -> bool {
        self.測った値 < self.下限
    }
}
