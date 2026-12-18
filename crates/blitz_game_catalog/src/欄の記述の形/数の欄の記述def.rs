//! @contract @explain 数の欄の記述: 長さ・角度・番号の欄の、既定値と、設定されていれば下限と上限。範囲を設定するたびに、下限が上限以下であることと、既定値が範囲内にあることを検査する。
//! 下限と上限どうしは丸め誤差を許さずに比べるので、既定値が両方の端と丸め誤差の範囲内で同じ数とみなされても、下限が上限をわずかに超える範囲はエラーになる。

#[path = "数の欄の記述def/数の欄の記述の素データdef.rs"]
mod 数の欄の記述の素データdef;

use blitz_design::{MValueObject, M不変Data};

use crate::{欄の値の記述の置き換えError, 範囲の端と比べる数};
pub(crate) use 数の欄の記述の素データdef::数の欄の記述の素データ;

/// @explain 数の欄の記述とは、数の欄1つの既定値と、利用者が動かせる範囲の下限と上限の組のことである。下限と上限はどちらも持たなくてよい。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 数の欄の記述<数> {
    既定値: 数,
    下限: Option<数>,
    上限: Option<数>,
}

impl<数: Clone> M不変Data for 数の欄の記述<数> {}
impl<数: Clone + PartialEq> MValueObject for 数の欄の記述<数> {}

impl<数: 範囲の端と比べる数> 数の欄の記述<数> {
    /// @explain 既定値から記述を作る。範囲は設定しない。
    pub fn from既定値(既定値: 数) -> Self {
        Self { 既定値, 下限: None, 上限: None }
    }

    /// @explain 下限を置き換えた記述を返す。下限が上限を超えるか、既定値が範囲の外になればエラーを返す。
    pub fn try_with下限(self, 下限: 数) -> Result<Self, 欄の値の記述の置き換えError> {
        Self { 下限: Some(下限), ..self }.check範囲と既定値が合う()
    }

    /// @explain 上限を置き換えた記述を返す。下限が上限を超えるか、既定値が範囲の外になればエラーを返す。
    pub fn try_with上限(self, 上限: 数) -> Result<Self, 欄の値の記述の置き換えError> {
        Self { 上限: Some(上限), ..self }.check範囲と既定値が合う()
    }

    pub fn 既定値(&self) -> 数 {
        self.既定値
    }

    /// @explain 下限。持たなければ無い。
    pub fn 下限(&self) -> Option<数> {
        self.下限
    }

    /// @explain 上限。持たなければ無い。
    pub fn 上限(&self) -> Option<数> {
        self.上限
    }

    /// @explain 値が下限以上かつ上限以下かを返す。設定されていない端は比較しない。比較方法は数の型が決める(`範囲の端と比べる数`)。
    pub fn 範囲に入るか(&self, 値: 数) -> bool {
        self.下限.is_none_or(|下限| 値.下限以上か(下限)) && self.上限.is_none_or(|上限| 値.上限以下か(上限))
    }

    // @explain 両端があれば下限が上限以下であることを丸め誤差を許さずに確認し、次に既定値が範囲に入るかを確認する。どちらかを満たさなければエラーを返す。
    fn check範囲と既定値が合う(self) -> Result<Self, 欄の値の記述の置き換えError> {
        if self.下限.zip(self.上限).is_some_and(|(下限, 上限)| 下限 > 上限) {
            return Err(欄の値の記述の置き換えError::下限が上限を超える);
        }
        if !self.範囲に入るか(self.既定値) {
            return Err(欄の値の記述の置き換えError::既定値が範囲の外);
        }
        Ok(self)
    }
}
