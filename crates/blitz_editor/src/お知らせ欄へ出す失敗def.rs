//! お知らせ欄へ出す失敗: エディターの画面の外で起きた失敗を、できなかったことと理由の文の組として持ち、エディターが開いていればお知らせ欄とログへ、開く前なら開いた後に、開いていなければログへ出すための値。
//!
//! お知らせ(`blitz_editor_view::お知らせ`)を直接作らないのは、お知らせが出した時刻を持ち、エディターを開く前に起きた失敗(起動のときの設定の読み込みとゲートウェイの起動)の時刻を、お知らせ欄へ出した時刻にするためである。理由を1つの文にするのは、お知らせ欄へ出すときの `お知らせ欄の持ち主::失敗を知らせる` である。

use std::fmt::Display;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_web_core::自動保存Error;

/// お知らせ欄へ出す失敗とは、できなかったことの文と、その理由の文の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct お知らせ欄へ出す失敗 {
    できなかったこと: String,
    理由: String,
}

impl M不変Data for お知らせ欄へ出す失敗 {}
impl MValueObject for お知らせ欄へ出す失敗 {}

impl お知らせ欄へ出す失敗 {
    /// できなかったことの文と、理由から作る。理由はこの時点で文にする。
    pub(crate) fn new(できなかったこと: &str, 理由: impl Display) -> Self {
        Self {
            できなかったこと: できなかったこと.to_string(),
            理由: 理由.to_string(),
        }
    }

    /// できなかったことの文。
    pub(crate) fn できなかったこと(&self) -> &str {
        &self.できなかったこと
    }

    /// 理由の文。
    pub(crate) fn 理由(&self) -> &str {
        &self.理由
    }

    /// お知らせ欄が無いときに、お知らせ欄へ出すときと同じ形の文をログへ残す。
    pub(crate) fn print失敗の行(&self) {
        log::error!("[blitz_editor] {}: {}", self.できなかったこと, self.理由);
    }

    /// 自動保存の失敗から作る。できなかったことは自動保存の失敗の文、理由は自動保存の失敗の説明である。
    pub(crate) fn from自動保存の失敗(失敗: &自動保存Error) -> Self {
        Self::new(&失敗.失敗した操作の文(), 失敗.説明())
    }

    /// 自動保存の失敗をログへ残す。お知らせ欄へ出さず、編集は止めない。
    pub(crate) fn print自動保存の失敗の行(失敗: &自動保存Error) {
        Self::from自動保存の失敗(失敗).print失敗の行();
    }
}
