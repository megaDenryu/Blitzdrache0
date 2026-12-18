//! @explain エディターの連絡先のJSONと、連絡先の型との変換。

use blitz_editor_core::{プロジェクトの識別子, リリースバージョンの番号, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_editor_gateway::ポート番号;

use super::エディターの連絡先;
use super::連絡先のread_error::連絡先のreadError;
use crate::連絡先のファイルdef::プロセスの番号の欄;
use blitz_form_version_json::JSONの書き方;

/// @contract エディターの連絡先が読み書きする保存の形のバージョン。
pub(super) const 読み書きするバージョン: 読み書きする保存の形のバージョン =
    読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(2));

/// @explain 連絡先の保存の形とは、識別子とプロセスの番号と前に出す頼みのポートを持つ、連絡先のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 連絡先の保存の形 {
    #[serde(rename = "識別子")]
    識別子: String,
    #[serde(flatten)]
    プロセスの番号の欄: プロセスの番号の欄,
    #[serde(rename = "前に出す頼みのポート")]
    前に出す頼みのポート: u16,
}

impl 連絡先の保存の形 {
    /// @explain 保存した内容から読む。保存の形のバージョンを先に確認し、読み書きするバージョンと違えば残りを読まない。
    pub(super) fn try_from_jsonバイト列(jsonバイト列: &[u8]) -> Result<Self, 連絡先のreadError> {
        blitz_form_version_json::try_parse_jsonバイト列(読み書きするバージョン, jsonバイト列)
    }

    pub(super) fn try_into連絡先(self) -> Result<エディターの連絡先, 連絡先のreadError> {
        Ok(エディターの連絡先 {
            識別子: プロジェクトの識別子::try_from表記(&self.識別子)?,
            プロセスの番号: self.プロセスの番号の欄.toプロセスの番号(),
            前に出す頼みのポート: ポート番号::try_new(self.前に出す頼みのポート)?,
        })
    }

    pub(super) fn from連絡先(連絡先: &エディターの連絡先) -> Self {
        Self {
            識別子: 連絡先.識別子.to表記(),
            プロセスの番号の欄: プロセスの番号の欄::fromプロセスの番号(連絡先.プロセスの番号),
            前に出す頼みのポート: 連絡先.前に出す頼みのポート.番号(),
        }
    }

    pub(super) fn try_to_jsonバイト列(&self) -> serde_json::Result<Vec<u8>> {
        blitz_form_version_json::try_to_jsonバイト列(読み書きするバージョン, self, JSONの書き方::整形)
    }
}
