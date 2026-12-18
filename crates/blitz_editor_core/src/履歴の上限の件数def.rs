//! @explain @contract 操作の履歴が取り消しのために持てる項目の件数の上限。層3は既定値を持たず、ファイルを開く呼び出し側が明示の値として渡す。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 履歴の上限の件数とは、操作の履歴が取り消せる項目として持てる件数の上限のことである。1以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 履歴の上限の件数(usize);

impl M不変Data for 履歴の上限の件数 {}
impl MValueObject for 履歴の上限の件数 {}

impl 履歴の上限の件数 {
    /// @explain 件数が1以上であることを確認して上限を作る。
    pub fn try_new(件数: usize) -> Result<Self, 履歴の上限の件数の生成Error> {
        if 件数 == 0 {
            return Err(履歴の上限の件数の生成Error::零件である);
        }
        Ok(Self(件数))
    }

    pub(crate) fn 超えているか(&self, 件数: usize) -> bool {
        件数 > self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 履歴の上限の件数の生成Error {
    /// @explain 上限が0件では、適用した直後の項目さえ取り消せない。
    #[error("履歴の上限の件数が0である(1以上でなければならない)")]
    零件である,
}

impl M不変Data for 履歴の上限の件数の生成Error {}
impl MValueObject for 履歴の上限の件数の生成Error {}
