//! @explain 組つきで書く区切り: 区切りの素データに、区切りの組(リリースバージョンと開発バージョン)を先頭に並べて書くための、書く側だけの形。

use blitz_editor_core::読み書きする保存の形のバージョン;
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct 組つきで書く区切り<'a, 形> {
    #[serde(rename = "リリースバージョン")]
    リリースバージョン: u32,
    #[serde(rename = "開発バージョン")]
    開発バージョン: u32,
    #[serde(flatten)]
    本体: &'a 形,
}

impl<'a, 形> 組つきで書く区切り<'a, 形> {
    pub(super) fn new(組: 読み書きする保存の形のバージョン, 本体: &'a 形) -> Self {
        let 書く組 = 組.書き込むバージョン();
        Self {
            リリースバージョン: 書く組.リリースバージョン().番号(),
            開発バージョン: 書く組.開発バージョン().番号(),
            本体,
        }
    }
}
