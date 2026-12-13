//! エラーの全文: 失敗の理由の全文と、そこから取る1行目。全文はログへ、1行目はお知らせ欄の文へ出すという組を、1つの型の1か所に置く。

use std::fmt::Display;

use crate::失敗を知らせる文def::失敗を知らせる文;

/// エラーの全文とは、失敗の理由を文にした全文のことである。ログへ全文を書き、お知らせ欄の文には1行目だけを使う。
#[derive(Debug)]
pub(in crate::再生の層の実装def) struct エラーの全文 {
    全文: String,
}

impl エラーの全文 {
    /// 失敗の理由から作る。理由はこの時点で文にする。
    pub(in crate::再生の層の実装def) fn from理由(理由: &dyn Display) -> Self {
        Self { 全文: 理由.to_string() }
    }

    /// 理由の1行目。理由が空なら空の文である。
    pub(in crate::再生の層の実装def) fn 一行目(&self) -> &str {
        self.全文.lines().next().unwrap_or_default()
    }

    /// 見出しを付けて、全文をエラーのログへ書く。
    pub(in crate::再生の層の実装def) fn ログへ書く(&self, 見出し: &str) {
        log::error!("[blitz_editor] {見出し}: {}", self.全文);
    }

    /// できなかったことの文と、1行目の理由から、お知らせ欄の文を作る。
    pub(in crate::再生の層の実装def) fn to失敗を知らせる文(&self, できなかったこと: &str) -> 失敗を知らせる文 {
        失敗を知らせる文::new(できなかったこと, self.一行目())
    }
}
