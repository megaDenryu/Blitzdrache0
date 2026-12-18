//! @explain 連絡先のプロセスの番号の欄。連絡先全体の読み書きと、このプロセス自身が書いた連絡先のファイルかの確認は、同じキーと数値の変換を使う。

use super::プロセスの番号;

/// @explain プロセスの番号の欄とは、連絡先のJSONのうち、プロセスの番号のキーと数値だけを読み書きする保存の形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct プロセスの番号の欄 {
    #[serde(rename = "プロセスの番号")]
    番号: u32,
}

impl プロセスの番号の欄 {
    pub(crate) fn fromプロセスの番号(番号: プロセスの番号) -> Self {
        Self { 番号: 番号.番号() }
    }

    pub(crate) fn toプロセスの番号(&self) -> プロセスの番号 {
        プロセスの番号::from保存した番号(self.番号)
    }
}
