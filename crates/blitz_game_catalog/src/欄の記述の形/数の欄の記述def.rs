//! 数の欄の記述: 長さ・角度・番号の欄の、既定値と、持っていれば下限と上限。既定値が下限と上限の間にあることを、範囲を置くときに見る。
//! 下限が上限を超える範囲は、既定値がその間に入れないので、同じ確認で拒まれる。

#[path = "数の欄の記述def/数の欄の記述の素データdef.rs"]
mod 数の欄の記述の素データdef;

use blitz_design::{MValueObject, M不変Data};

use crate::{欄の値の記述の置き換えError, 範囲の端と比べる数};
pub(crate) use 数の欄の記述の素データdef::数の欄の記述の素データ;

/// 数の欄の記述とは、数の欄1つの既定値と、利用者が動かせる範囲の下限と上限の組のことである。下限と上限はどちらも持たなくてよい。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 数の欄の記述<数> {
    既定値: 数,
    下限: Option<数>,
    上限: Option<数>,
}

impl<数: Clone> M不変Data for 数の欄の記述<数> {}
impl<数: Clone + PartialEq> MValueObject for 数の欄の記述<数> {}

impl<数: 範囲の端と比べる数> 数の欄の記述<数> {
    /// 既定値から作る。範囲は持たない。
    pub fn from既定値(既定値: 数) -> Self {
        Self { 既定値, 下限: None, 上限: None }
    }

    /// 下限を置き換えた記述。既定値が範囲の外になれば拒む。
    pub fn try_with下限(self, 下限: 数) -> Result<Self, 欄の値の記述の置き換えError> {
        Self { 下限: Some(下限), ..self }.check既定値が範囲に入る()
    }

    /// 上限を置き換えた記述。既定値が範囲の外になれば拒む。
    pub fn try_with上限(self, 上限: 数) -> Result<Self, 欄の値の記述の置き換えError> {
        Self { 上限: Some(上限), ..self }.check既定値が範囲に入る()
    }

    /// 既定値。
    pub fn 既定値(&self) -> 数 {
        self.既定値
    }

    /// 下限。持たなければ無い。
    pub fn 下限(&self) -> Option<数> {
        self.下限
    }

    /// 上限。持たなければ無い。
    pub fn 上限(&self) -> Option<数> {
        self.上限
    }

    /// 値が下限以上かつ上限以下か。持たない端は見ない。比べ方は数の型が決める(`範囲の端と比べる数`)。
    pub fn 範囲に入るか(&self, 値: 数) -> bool {
        self.下限.is_none_or(|下限| 値.下限以上か(下限)) && self.上限.is_none_or(|上限| 値.上限以下か(上限))
    }

    // 既定値が範囲に入ることを見て、入らなければ拒む。
    fn check既定値が範囲に入る(self) -> Result<Self, 欄の値の記述の置き換えError> {
        if !self.範囲に入るか(self.既定値) {
            return Err(欄の値の記述の置き換えError::既定値が範囲の外);
        }
        Ok(self)
    }
}
