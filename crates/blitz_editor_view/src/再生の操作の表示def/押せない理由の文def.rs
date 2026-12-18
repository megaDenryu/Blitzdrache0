//! @explain 押せない理由の文: 操作の行とボタンを押せないときに、利用者へ見せる理由。再生の入口は説明の「再生できない: 」の後ろへ続け、編集の受け付けは押せない見た目の説明の頭へ添える。
use crate::画面の文;
use blitz_design::{MValueObject, M不変Data};

/// @proof 押せない理由の文とは、操作の行とボタンを押せないときに、押せない理由を述べる文のことである。再生の入口の理由は層6が読み込み器の答えから作って渡し、編集の受け付けの理由は編集の受け付けが作る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 押せない理由の文(画面の文);
impl M不変Data for 押せない理由の文 {}
impl MValueObject for 押せない理由の文 {}
impl 押せない理由の文 {
    /// @explain 理由の文は層6が決めた文字列を受ける。
    pub fn from画面の文(理由: 画面の文) -> Self {
        Self(理由)
    }
    pub fn 画面の文(&self) -> &画面の文 {
        &self.0
    }

    pub fn 表記(&self) -> &str {
        self.0.as表示する文字()
    }
}
