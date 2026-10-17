//! シーンビューへ重ねる線: 層6が描画ごとに求め、シーンビューの欄の矩形の上へ egui で重ねて描く折れ線の並び。ギズモの線がこの型で届く。
//! 点は、シーンを描く物理画素の矩形の左上を原点に、右と下へ測った物理画素の数で持つ。層4は、点あたり画素数で論理の点へ直して描く。
//! 層4はギズモの操作の種類を持つが、取っ手と軸(層5の型)を知らないため、色は軸の色と強調の色の区別だけを受け取る。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の8。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::物理画素の実数;

/// 重ねる点とは、シーンを描く矩形の左上から右へ測った物理画素の実数と、下へ測った物理画素の実数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 重ねる点 {
    右へ: 物理画素の実数,
    下へ: 物理画素の実数,
}

impl M不変Data for 重ねる点 {}
impl MValueObject for 重ねる点 {}

impl 重ねる点 {
    /// 右へ測った物理画素の実数と、下へ測った物理画素の実数から作る。
    pub fn new(右へ: 物理画素の実数, 下へ: 物理画素の実数) -> Self {
        Self { 右へ, 下へ }
    }

    /// 右へ測った物理画素の実数。
    pub fn 右へ(&self) -> 物理画素の実数 {
        self.右へ
    }

    /// 下へ測った物理画素の実数。
    pub fn 下へ(&self) -> 物理画素の実数 {
        self.下へ
    }
}

/// 重ねる色とは、重ねる線の色の区別のことであり、x 軸の赤と y 軸の緑と z 軸の青と、つかんでいる線の強調の黄である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 重ねる色 {
    /// x 軸の色(`#ef4444`)。
    赤,
    /// y 軸の色(`#22c55e`)。
    緑,
    /// z 軸の色(`#3b82f6`)。
    青,
    /// つかんでいる取っ手を強調する色。
    黄,
}

impl M不変Data for 重ねる色 {}
impl MValueObject for 重ねる色 {}

/// 重ねる折れ線とは、色と、点を順につないだ折れ線の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 重ねる折れ線 {
    色: 重ねる色,
    点の並び: Vec<重ねる点>,
}

impl M不変Data for 重ねる折れ線 {}
impl MValueObject for 重ねる折れ線 {}

impl 重ねる折れ線 {
    /// 色と点の並びから作る。
    pub fn new(色: 重ねる色, 点の並び: Vec<重ねる点>) -> Self {
        Self { 色, 点の並び }
    }

    /// 色。
    pub fn 色(&self) -> 重ねる色 {
        self.色
    }

    /// 順につなぐ点の並び。
    pub fn 点の並び(&self) -> &[重ねる点] {
        &self.点の並び
    }
}

/// シーンビューへ重ねる線とは、1枚のシーンビューの矩形の上へ重ねて描く折れ線の並びのことである。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct シーンビューへ重ねる線 {
    折れ線の並び: Vec<重ねる折れ線>,
}

impl M不変Data for シーンビューへ重ねる線 {}
impl MValueObject for シーンビューへ重ねる線 {}

impl シーンビューへ重ねる線 {
    /// 折れ線の並びから作る。
    pub fn new(折れ線の並び: Vec<重ねる折れ線>) -> Self {
        Self { 折れ線の並び }
    }

    /// 重ねる折れ線の並び。
    pub fn 折れ線の並び(&self) -> &[重ねる折れ線] {
        &self.折れ線の並び
    }
}
