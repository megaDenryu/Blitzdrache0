//! @purpose @contract @see 安定ID: アセットをファイルパスでなく論理名で参照するための識別子。
//! パス直接参照を禁じ、カタログ経由の解決を強制する。
//! 参照: `_doc/計画/ユビキタス言語/資産ストリーミング/データ/確定した語.md`「安定ID（アセットID）」。

use std::fmt;

/// @explain @purpose アセットの論理名。順序は文字列のバイトの昇順である。カタログが全項目を決まった順に返すために持つ。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct アセットID(String);

impl アセットID {
    /// @contract @explain 空文字を拒否した安定IDを生成する。
    pub fn try_new(名前: &str) -> Result<Self, アセットIDの生成Error> {
        if 名前.is_empty() {
            return Err(アセットIDの生成Error::空文字);
        }
        Ok(Self(名前.to_string()))
    }

    pub fn 文字列を返す(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for アセットID {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum アセットIDの生成Error {
    #[error("アセットIDは空文字にできない")]
    空文字,
}
