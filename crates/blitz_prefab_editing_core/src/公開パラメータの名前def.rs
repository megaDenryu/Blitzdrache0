//! @coupled 表示名を読み込むときも利用者が付ける名前の規則を使う。
use blitz_model_editing_core::{利用者が付ける名前, 利用者が付ける名前の生成Error};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct 公開パラメータの名前(利用者が付ける名前);
impl 公開パラメータの名前 {
    /// @contract 空、制御文字、64文字を超えた名前を断る。
    pub fn try_from文字列(文字列: &str) -> Result<Self, 利用者が付ける名前の生成Error> {
        利用者が付ける名前::try_from文字列(文字列).map(Self)
    }
    /// @proof 画面に表示する文字列。
    pub fn 文字列(&self) -> &str {
        self.0.文字列()
    }
}
impl TryFrom<String> for 公開パラメータの名前 {
    type Error = 利用者が付ける名前の生成Error;
    fn try_from(値: String) -> Result<Self, Self::Error> {
        Self::try_from文字列(&値)
    }
}
impl From<公開パラメータの名前> for String {
    fn from(値: 公開パラメータの名前) -> Self {
        値.文字列().to_owned()
    }
}
impl blitz_design::M不変Data for 公開パラメータの名前 {}
impl blitz_design::MValueObject for 公開パラメータの名前 {}
