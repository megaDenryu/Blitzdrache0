//! @explain プロジェクトの表示名。目印に保存し、ランチャーとエディターの題名とブラウザの上端に出す、空でない名前。

use blitz_design::{MValueObject, M不変Data};

/// @explain プロジェクトの名前とは、目印に保存する、空でない表示名のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct プロジェクトの名前(String);

impl M不変Data for プロジェクトの名前 {}
impl MValueObject for プロジェクトの名前 {}

/// @explain プロジェクトの名前の生成Errorとは、空の表示名を渡した失敗のことである。
#[derive(Debug, thiserror::Error)]
#[error("プロジェクトの名前が空である")]
pub struct プロジェクトの名前の生成Error;

impl プロジェクトの名前 {
    /// @explain 空でないことを確認して名前を作る。空白だけの文字列も空として断る。
    pub fn try_from文字列(名前: String) -> Result<Self, プロジェクトの名前の生成Error> {
        if 名前.trim().is_empty() {
            return Err(プロジェクトの名前の生成Error);
        }
        Ok(Self(名前))
    }

    pub fn 文字列(&self) -> &str {
        &self.0
    }
}
