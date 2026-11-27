//! 植物の絵の注文。

use blitz_design::{MParameter, M不変Data};

use super::{ずれ, 場面の揺れ, 幅と高さ, 成長の割合, 点, 画素の倍率};

/// 植物の絵の注文とは、植物の絵の控えへ毎フレーム渡す、区画の位置・区画の大きさ・画素の倍率・成長の割合・揺れのことである。
/// 区画の位置は egui の点の座標の区画の左上であり、場面は区画の左上を原点とした座標で配置する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 植物の絵の注文 {
    区画の位置: 点,
    大きさ: 幅と高さ,
    画素の倍率: 画素の倍率,
    成長: 成長の割合,
    揺れ: 場面の揺れ,
}

impl M不変Data for 植物の絵の注文 {}
impl MParameter for 植物の絵の注文 {}

impl 植物の絵の注文 {
    /// 区画の位置・区画の大きさ・画素の倍率・成長の割合・揺れから作る。
    pub const fn from区画の位置と大きさ(区画の位置: 点, 大きさ: 幅と高さ, 画素の倍率: 画素の倍率, 成長: 成長の割合, 揺れ: 場面の揺れ) -> Self {
        Self {
            区画の位置, 大きさ, 画素の倍率, 成長, 揺れ
        }
    }

    /// 区画の左上の位置(egui の点の座標)。
    pub const fn 区画の位置(&self) -> 点 {
        self.区画の位置
    }

    /// 区画の大きさ。
    pub const fn 大きさ(&self) -> 幅と高さ {
        self.大きさ
    }

    /// 画素の倍率。
    pub const fn 画素の倍率(&self) -> 画素の倍率 {
        self.画素の倍率
    }

    /// 成長の割合。
    pub const fn 成長(&self) -> 成長の割合 {
        self.成長
    }

    /// 揺れ。
    pub const fn 揺れ(&self) -> 場面の揺れ {
        self.揺れ
    }

    /// 区画の位置だけを替えた注文。取っておく図形の鍵を、区画の位置を除いて比べるのに使う。
    #[must_use]
    pub fn with区画の位置(&self, 区画の位置: 点) -> Self {
        Self { 区画の位置, ..*self }
    }

    // 局所の座標を egui の点の座標へ写す平行移動の量。
    pub(super) const fn calc区画のずれ(&self) -> ずれ {
        ずれ::from成分(self.区画の位置.x(), self.区画の位置.y())
    }
}
