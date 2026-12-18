//! @explain @purpose @rejected @coupled @see 履歴の操作: 利用者がキーかボタンかメニューで求めた、開いているファイルの操作の履歴を取り消す・やり直すの2つの操作。
//!
//! ファイルの操作(新しく作る・開く・保存する・閉じる)と別の列挙にするのは、こちらが開いている編集ファイルの履歴を動かす操作であり、ファイルを開く・閉じる・保存する手順を通らないためである。
//! ショートカットキーとメニューの文言は `エディターの操作の一覧` が1か所で持つ。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「6.4 取り消しとやり直し」。

use blitz_design::{MValueObject, M不変Data};

/// @proof 履歴の操作とは、利用者が求めた、開いているファイルの直前の操作を取り消すか、取り消した操作をやり直すかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 履歴の操作 {
    /// @explain Ctrl+Z。直前の操作を取り消す。
    取り消す,
    /// @explain Ctrl+Shift+Z か Ctrl+Y。取り消した操作をやり直す。
    やり直す,
}

impl M不変Data for 履歴の操作 {}
impl MValueObject for 履歴の操作 {}
