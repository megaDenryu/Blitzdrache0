//! 根の茎の定義と場面の定義。

use blitz_design::M不変Data;

use super::{基準の長さの決め方, 後から付ける部品, 根の形, 茎の定義};

/// 根の茎の定義とは、場面に直に生える茎の定義のことである。根の形(パネルに対する割合の4つの制御点)と茎の定義を持つ。
#[derive(Debug, Clone)]
pub struct 根の茎の定義 {
    形: 根の形,
    茎: 茎の定義,
}

impl M不変Data for 根の茎の定義 {}

impl 根の茎の定義 {
    /// 根の形と茎の定義から作る。
    pub const fn from形と茎(形: 根の形, 茎: 茎の定義) -> Self {
        Self { 形, 茎 }
    }

    /// 根の形。
    pub const fn 形(&self) -> 根の形 {
        self.形
    }

    /// 茎の定義。
    pub const fn 茎(&self) -> &茎の定義 {
        &self.茎
    }
}

/// 場面の定義とは、1つのパネルの植物の場面を、パネルの大きさに依らずに書いたもののことである。基準の長さの決め方・揺れの速さと位相・根の茎の列・後から付ける部品の列を持つ。
/// 根の茎の番号が奥行きになり、小さいほど奥に描く。
#[derive(Debug, Clone)]
pub struct 場面の定義 {
    基準の決め方: 基準の長さの決め方,
    揺れの速さ: f64,
    揺れの位相: f64,
    根の茎list: Vec<根の茎の定義>,
    後から付ける部品list: Vec<後から付ける部品>,
}

impl M不変Data for 場面の定義 {}

impl 場面の定義 {
    /// 基準の長さの決め方から作る。根の茎も部品も無く、揺れの速さと位相は0である。
    pub fn from基準の決め方(基準の決め方: 基準の長さの決め方) -> Self {
        Self {
            基準の決め方,
            揺れの速さ: 0.0,
            揺れの位相: 0.0,
            根の茎list: Vec::new(),
            後から付ける部品list: Vec::new(),
        }
    }

    /// 揺れの速さ(経過秒に掛ける係数)を決めた場面の定義。
    #[must_use]
    pub fn with揺れの速さ(mut self, 揺れの速さ: f64) -> Self {
        self.揺れの速さ = 揺れの速さ;
        self
    }

    /// 揺れの位相を決めた場面の定義。
    #[must_use]
    pub fn with揺れの位相(mut self, 揺れの位相: f64) -> Self {
        self.揺れの位相 = 揺れの位相;
        self
    }

    /// 根の茎を1本足した場面の定義。足した順に奥行きが大きくなる。
    #[must_use]
    pub fn with根の茎(mut self, 根の茎: 根の茎の定義) -> Self {
        self.根の茎list.push(根の茎);
        self
    }

    /// 後から付ける部品を1つ足した場面の定義。足した順に付ける。
    #[must_use]
    pub fn with後から付ける部品(mut self, 部品: 後から付ける部品) -> Self {
        self.後から付ける部品list.push(部品);
        self
    }

    /// 基準の長さの決め方。
    pub const fn 基準の決め方(&self) -> 基準の長さの決め方 {
        self.基準の決め方
    }

    /// 揺れの速さ。
    pub const fn 揺れの速さ(&self) -> f64 {
        self.揺れの速さ
    }

    /// 揺れの位相。
    pub const fn 揺れの位相(&self) -> f64 {
        self.揺れの位相
    }

    /// 根の茎の列。
    pub fn 根の茎list(&self) -> &[根の茎の定義] {
        &self.根の茎list
    }

    /// 後から付ける部品の列。
    pub fn 後から付ける部品list(&self) -> &[後から付ける部品] {
        &self.後から付ける部品list
    }
}
