//! 進行の定義のファイルの案内。ファイルの場所と、あるか無いかの状態を、利用者へ見せる値にする。状態は `進行のフォルダー::ファイルの状態` が答え、ここは表示だけを持つ。

use blitz_progress_editing_core::{進行のフォルダー, 進行の定義のファイルの状態};
use serde_json::{Map, Value, json};

/// 進行の定義のファイルの案内とは、進行の定義のファイルの場所の文字列と、ファイルの状態の組のことである。
#[derive(Clone)]
pub(super) struct 進行の定義のファイルの案内 {
    場所: String,
    状態: 進行の定義のファイルの状態,
}

impl 進行の定義のファイルの案内 {
    /// 進行のフォルダーが答えるファイルの場所と状態から作る。
    pub(super) fn from進行のフォルダー(進行: &進行のフォルダー) -> Self {
        Self {
            場所: 進行.ファイル().to_string(),
            状態: 進行.ファイルの状態(),
        }
    }

    /// この案内の欄(`進行の定義のファイル`・`進行の定義のファイルの状態`・`進行の定義のファイルの状態の表示`)を、JSON の欄mapへ足す。
    pub(super) fn 欄mapへ足す(&self, 欄map: &mut Map<String, Value>) {
        let 状態の名前 = match self.状態 {
            進行の定義のファイルの状態::ある => "ある",
            進行の定義のファイルの状態::無い => "無い",
        };
        欄map.insert("進行の定義のファイル".to_string(), json!(self.場所));
        欄map.insert("進行の定義のファイルの状態".to_string(), json!(状態の名前));
        欄map.insert("進行の定義のファイルの状態の表示".to_string(), json!(self.状態.to_string()));
    }

    /// この案内を、人が読む1行にする。
    pub(super) fn to行(&self) -> String {
        format!("{}: {}", self.状態, self.場所)
    }
}
