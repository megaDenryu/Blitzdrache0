//! @explain @contract @purpose 建物定義IDの値オブジェクト。建物外形カタログの定義1件を指す名前であり、空の文字列を持てない。
//! JSONは裸の文字列として持つが、読み取りは生成の検査を必ず通す(直列化の透過と不変条件の維持を両立させる)。

use serde::{Deserialize, Deserializer, Serialize};

use super::検証error::資源の確認Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct 建物定義ID(String);

impl 建物定義ID {
    pub fn try_new(文字列: impl Into<String>) -> Result<Self, 資源の確認Error> {
        let 文字列 = 文字列.into();
        if 文字列.trim().is_empty() {
            return Err(資源の確認Error::識別子が空);
        }
        Ok(Self(文字列))
    }

    pub fn 文字列(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for 建物定義ID {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.文字列())
    }
}

impl<'de> Deserialize<'de> for 建物定義ID {
    fn deserialize<入力元: Deserializer<'de>>(入力元: 入力元) -> Result<Self, 入力元::Error> {
        let 文字列 = String::deserialize(入力元)?;
        Self::try_new(文字列).map_err(serde::de::Error::custom)
    }
}
