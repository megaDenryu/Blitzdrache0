//! 目印に保存する、空でないプロジェクトの表示名。

use blitz_design::{MValueObject, M不変Data};

/// プロジェクトの名前とは、目印に保存する、空でない表示名のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct プロジェクトの名前(String);

impl M不変Data for プロジェクトの名前 {}
impl MValueObject for プロジェクトの名前 {}

/// プロジェクトの名前の生成Errorとは、空の表示名を渡した失敗のことである。
#[derive(Debug, thiserror::Error)]
#[error("プロジェクトの名前が空である")]
pub(crate) struct プロジェクトの名前の生成Error;

impl プロジェクトの名前 {
    pub(crate) fn try_from文字列(名前: String) -> Result<Self, プロジェクトの名前の生成Error> {
        if 名前.trim().is_empty() {
            return Err(プロジェクトの名前の生成Error);
        }
        Ok(Self(名前))
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }
}
