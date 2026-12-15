//! エラーの全文: 失敗の理由の全文と、そこから取る1行目。全文はログと詳しい内容へ、1行目はゲームのコードが止まったときのお知らせの引用へ出すという役割を、1つの型にまとめる。

use std::fmt::Display;

/// エラーの全文とは、失敗の理由を文にした全文のことである。ログへ全文を書き、画面には1行目だけをゲームのコードの知らせとして引用する。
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

    /// 理由の全文。お知らせの詳しい内容に書き足す。
    pub(in crate::再生の層の実装def) fn 全文(&self) -> &str {
        &self.全文
    }

    /// 見出しを付けて、全文をエラーのログへ書く。
    pub(in crate::再生の層の実装def) fn ログへ書く(&self, 見出し: &str) {
        log::error!("[blitz_editor] {見出し}: {}", self.全文);
    }
}
