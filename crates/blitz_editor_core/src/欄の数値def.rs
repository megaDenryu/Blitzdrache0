//! 欄の数値: インスペクターの数の欄に出す倍精度の値と、利用者が動かせる範囲の下限と上限。下限と上限はどちらも持たなくてよい。
//! 単位は持たない。単位は `欄の値` の選択肢(メートル・度・倍率)が表す。
//! 下限と上限は、両方を持つとき下限が上限以下である。下限と上限を置き換えるメソッドがこの不変条件を確かめるため、下限が上限を超える値は作れない。

use blitz_design::{MValueObject, M不変Data};

/// 欄の数値とは、数の欄に出す倍精度の値と、持っていれば動かせる範囲の下限と上限の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 欄の数値 {
    値: f64,
    下限: Option<f64>,
    上限: Option<f64>,
}

impl M不変Data for 欄の数値 {}
impl MValueObject for 欄の数値 {}

impl 欄の数値 {
    /// 下限も上限も持たない値から作る。
    pub fn new(値: f64) -> Self {
        Self { 値, 下限: None, 上限: None }
    }

    /// 値だけを置き換えた欄の数値。層4が利用者の動かした値を確定するときに使う。
    #[must_use]
    pub fn with値(self, 値: f64) -> Self {
        Self { 値, ..self }
    }

    /// 下限を置き換えた欄の数値。下限が数でないか、持っている上限を超えれば拒む。
    pub fn try_with下限(self, 下限: f64) -> Result<Self, 欄の数値の置き換えError> {
        Self { 下限: Some(下限), ..self }.check範囲()
    }

    /// 上限を置き換えた欄の数値。上限が数でないか、持っている下限を下回れば拒む。
    pub fn try_with上限(self, 上限: f64) -> Result<Self, 欄の数値の置き換えError> {
        Self { 上限: Some(上限), ..self }.check範囲()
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

    // 下限と上限が数であり、両方を持つなら下限が上限以下であることを確かめる。
    fn check範囲(self) -> Result<Self, 欄の数値の置き換えError> {
        if self.下限.is_some_and(f64::is_nan) || self.上限.is_some_and(f64::is_nan) {
            return Err(欄の数値の置き換えError::範囲の端が数でない);
        }
        if let (Some(下限), Some(上限)) = (self.下限, self.上限)
            && 下限 > 上限
        {
            return Err(欄の数値の置き換えError::下限が上限を超える { 下限, 上限 });
        }
        Ok(self)
    }
}

/// 欄の数値の置き換えErrorとは、下限か上限を置き換えた欄の数値を作れない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 欄の数値の置き換えError {
    /// 下限か上限が数でない(非数)。
    #[error("欄の数値の範囲の端が数でない")]
    範囲の端が数でない,
    /// 下限が上限を超える。
    #[error("欄の数値の下限({下限})が上限({上限})を超える")]
    下限が上限を超える {
        /// 置き換えた後の下限。
        下限: f64,
        /// 置き換えた後の上限。
        上限: f64,
    },
}

impl M不変Data for 欄の数値の置き換えError {}
impl MValueObject for 欄の数値の置き換えError {}

#[cfg(test)]
#[path = "欄の数値def/欄の数値tests.rs"]
mod 欄の数値tests;
