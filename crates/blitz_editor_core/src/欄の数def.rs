//! 欄の数: インスペクターの数の欄に出す倍精度の値と、利用者が動かせる範囲の下限と上限。下限と上限はどちらも持たなくてよい。
//! 単位は持たない。単位は `欄の値` の選択肢(メートル・度・倍率)が表す。

use blitz_design::{MValueObject, M不変Data};

/// 欄の数とは、数の欄に出す倍精度の値と、持っていれば動かせる範囲の下限と上限の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 欄の数 {
    値: f64,
    下限: Option<f64>,
    上限: Option<f64>,
}

impl M不変Data for 欄の数 {}
impl MValueObject for 欄の数 {}

impl 欄の数 {
    /// 下限も上限も持たない値から作る。
    pub fn new(値: f64) -> Self {
        Self { 値, 下限: None, 上限: None }
    }

    /// 値だけを置き換えた欄の数。層4が利用者の動かした値を確定するときに使う。
    #[must_use]
    pub fn with値(self, 値: f64) -> Self {
        Self { 値, ..self }
    }

    /// 下限を置き換えた欄の数。
    #[must_use]
    pub fn with下限(self, 下限: f64) -> Self {
        Self { 下限: Some(下限), ..self }
    }

    /// 上限を置き換えた欄の数。
    #[must_use]
    pub fn with上限(self, 上限: f64) -> Self {
        Self { 上限: Some(上限), ..self }
    }

    /// 値。
    pub fn 値(&self) -> f64 {
        self.値
    }

    /// 下限。持たなければ無い。
    pub fn 下限(&self) -> Option<f64> {
        self.下限
    }

    /// 上限。持たなければ無い。
    pub fn 上限(&self) -> Option<f64> {
        self.上限
    }
}
