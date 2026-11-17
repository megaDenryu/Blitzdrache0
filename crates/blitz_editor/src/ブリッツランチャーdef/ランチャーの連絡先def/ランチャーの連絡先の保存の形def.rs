//! ランチャーの連絡先のJSONと、連絡先の型との変換。

use blitz_editor_core::{リリースバージョンの番号, 保存の形のバージョン, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_editor_gateway::ポート番号;

use super::ランチャーの連絡先;
use super::ランチャーの連絡先のreaderrordef::ランチャーの連絡先のreadError;
use crate::保存の形のバージョンつきの読み書き::{self, JSONの書き方};
use crate::連絡先のファイルdef::プロセスの番号;

/// ランチャーの連絡先が読み書きする保存の形のバージョン。
pub(super) const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::from保存の形のバージョン(保存の形のバージョン::fromリリースバージョンと開発バージョン(
    リリースバージョンの番号::from番号(0),
    開発バージョンの番号::from番号(1),
));

/// ランチャーの連絡先の保存の形とは、プロセスの番号と前に出す頼みのポートを持つ、ランチャーの連絡先のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct ランチャーの連絡先の保存の形 {
    #[serde(rename = "プロセスの番号")]
    プロセスの番号: u32,
    #[serde(rename = "前に出す頼みのポート")]
    前に出す頼みのポート: u16,
}

impl ランチャーの連絡先の保存の形 {
    /// 保存した内容から読む。保存の形のバージョンを先に確かめ、読み書きするバージョンと違えば残りを読まない。
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, ランチャーの連絡先のreadError> {
        保存の形のバージョンつきの読み書き::try_parse内容(読み書きするバージョン, 内容)
    }

    pub(super) fn try_into連絡先(self) -> Result<ランチャーの連絡先, ランチャーの連絡先のreadError> {
        Ok(ランチャーの連絡先::fromプロセスの番号とポート(
            プロセスの番号::from保存した番号(self.プロセスの番号),
            ポート番号::try_new(self.前に出す頼みのポート)?,
        ))
    }

    pub(super) fn from連絡先(連絡先: &ランチャーの連絡先) -> Self {
        Self {
            プロセスの番号: 連絡先.プロセスの番号().番号(),
            前に出す頼みのポート: 連絡先.前に出す頼みのポート().番号(),
        }
    }

    pub(super) fn try_to内容(&self) -> serde_json::Result<Vec<u8>> {
        保存の形のバージョンつきの読み書き::to内容(読み書きするバージョン, self, JSONの書き方::整形)
    }
}
