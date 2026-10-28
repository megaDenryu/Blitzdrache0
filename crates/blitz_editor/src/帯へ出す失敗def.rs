//! 帯へ出す失敗: エディターの画面の外(イベントループの受け手と Web 配信)で起きた失敗を、できなかったことと理由の文の組として持ち、エディターが開いていればお知らせの帯へ、開く前なら開いた後に、開いていなければ標準エラー出力へ出すための値。
//!
//! お知らせ(`blitz_editor_view::お知らせ`)を直接作らないのは、お知らせが出した時刻を持ち、エディターを開く前に起きた失敗(起動のときの設定の読み込みとゲートウェイの起動)の時刻を、帯へ出した時刻にするためである。理由を1つの文にするのは、帯へ出すときの `エディターの画面::失敗を知らせる` である。

use std::fmt::Display;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_web_core::自動保存の失敗;

/// 帯へ出す失敗とは、できなかったことの文と、その理由の文の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 帯へ出す失敗 {
    できなかったこと: String,
    理由: String,
}

impl M不変Data for 帯へ出す失敗 {}
impl MValueObject for 帯へ出す失敗 {}

impl 帯へ出す失敗 {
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

    /// お知らせの帯が無いとき(画面なしの起動と、エディターを閉じた後)に、標準エラー出力へ1行出す。帯へ出すときと同じ形の文にする。
    pub(crate) fn print失敗の行(&self) {
        eprintln!("[blitz_editor] {}: {}", self.できなかったこと, self.理由);
    }

    /// 自動保存のファイルを書けなかった・消せなかった・戻せなかったことを、標準エラー出力へ1行出す。帯へ出さず、編集は止めない。
    pub(crate) fn print自動保存の失敗の行(失敗: &自動保存の失敗) {
        Self::new(&失敗.できなかったこと(), 失敗.説明()).print失敗の行();
    }
}
