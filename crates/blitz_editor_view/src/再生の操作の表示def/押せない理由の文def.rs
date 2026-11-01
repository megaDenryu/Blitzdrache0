//! 押せない理由の文: 再生のボタンと行を押せないときに、説明の「再生できない: 」の後ろへ続ける理由。
use blitz_design::{MValueObject, M不変Data};

/// 押せない理由の文とは、再生のボタンと行を押せないときに、押せない理由を述べる文のことである。層6が、読み込み器の答えから作って渡す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 押せない理由の文(String);
impl M不変Data for 押せない理由の文 {}
impl MValueObject for 押せない理由の文 {}
impl 押せない理由の文 {
    /// 理由の文は層6が決めた文字列を受ける。
    pub fn from表記(理由: String) -> Self {
        Self(理由)
    }
    /// 理由の文は画面へ出す表記を返す。
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
