//! 通信で運ぶ、プロジェクト置き場からの相対パスの表記。確かめる前の文字列であり、要求の受け手が道具の拡張子を知ってから `置き場からの相対パス` へ確かめて読む。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::ファイルの拡張子;
use serde::{Deserialize, Serialize};

/// 置き場からの相対パスの表記とは、ブラウザと Web の契約がやり取りする、プロジェクト置き場からの相対パスを斜線で区切って書いた文字列のことである。確かめる前であり、置き場の外を指しうる。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct 置き場からの相対パスの表記(String);

impl M不変Data for 置き場からの相対パスの表記 {}
impl MValueObject for 置き場からの相対パスの表記 {}

impl 置き場からの相対パスの表記 {
    /// 文字列を表記として包む。確かめは `置き場からの相対パス::try_from表記` が行う。
    pub fn new(表記: &str) -> Self {
        Self(表記.to_string())
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }

    // 表記の最後の点と拡張子を除いた表記。その拡張子で終わっていなければ無い。
    pub(crate) fn 拡張子を除いた表記(&self, 拡張子: &ファイルの拡張子) -> Option<Self> {
        self.0.strip_suffix(&format!(".{拡張子}")).map(Self::new)
    }
}

impl fmt::Display for 置き場からの相対パスの表記 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}
