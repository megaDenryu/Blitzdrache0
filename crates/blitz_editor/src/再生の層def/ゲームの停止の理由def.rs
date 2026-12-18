//! @explain @purpose ゲームの停止の理由: 利用者のゲームのコードが伝えた本文。読み込み器の型には依存しない。
//! エディターやライブラリの誤りは引用せず、この型だけが利用者の言葉を引用する。

use blitz_editor_view::{利用者が書いた文, 画面に出す理由, 画面の文, 画面の案内};
use thiserror::Error;

/// @explain ゲームの停止の理由とは、ゲームを止めたコードが書いた文と、止まった場所を含む全文のことである。
#[derive(Debug, Error)]
#[error("{0}")]
pub(crate) struct ゲームの停止の理由(String);

impl ゲームの停止の理由 {
    pub(crate) fn fromゲームが書いた本文(本文: &str) -> Self {
        Self(本文.to_owned())
    }
}

impl 画面に出す理由 for ゲームの停止の理由 {
    fn 画面への案内(&self) -> 画面の案内 {
        let 文 = match self.0.lines().next() {
            None | Some("") => 画面の文::from定数("ゲームのコードの実行中に問題が起きました。"),
            Some(一行目) => 画面の文!("ゲームのコードの知らせ:「", 利用者が書いた文::from利用者が書いた文字列(一行目.to_owned()), "」。"),
        };
        画面の案内::new(文).with次にすること(画面の文::from定数("ゲームのコードを直して、「再生する」をもう一度押してください。"))
    }
}
