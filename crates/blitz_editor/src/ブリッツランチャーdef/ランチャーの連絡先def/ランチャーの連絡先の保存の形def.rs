//! ランチャーの連絡先のJSONと、連絡先の型との変換。

use blitz_editor_core::{保存の形のバージョン, 読み書きする保存の形のバージョン};
use blitz_editor_gateway::ポート番号;

use super::ランチャーの連絡先;
use super::ランチャーの連絡先のreaderrordef::ランチャーの連絡先のreadError;
use crate::エディターの利用者ごとの設定def::バージョン確認用の保存の形;
use crate::連絡先のファイルdef::プロセスの番号;

pub(super) const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::new(保存の形のバージョン::new(0, 0));

/// ランチャーの連絡先の保存の形とは、バージョンの組とプロセスの番号と前に出す頼みのポートを持つ、ランチャーの連絡先のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct ランチャーの連絡先の保存の形 {
    リリースバージョン: u32,
    開発バージョン: u32,
    #[serde(rename = "プロセスの番号")]
    プロセスの番号: u32,
    #[serde(rename = "前に出す頼みのポート")]
    前に出す頼みのポート: u16,
}

impl ランチャーの連絡先の保存の形 {
    /// 保存した内容から読む。バージョンを先に確かめ、読める範囲の外なら残りを読まない。
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, ランチャーの連絡先のreadError> {
        let バージョンだけ = バージョン確認用の保存の形::try_from内容(内容)?;
        読み書きするバージョン.check読めるか(バージョンだけ.バージョン())?;
        Ok(serde_json::from_slice(内容)?)
    }

    pub(super) fn try_into連絡先(self) -> Result<ランチャーの連絡先, ランチャーの連絡先のreadError> {
        Ok(ランチャーの連絡先::fromプロセスの番号とポート(
            プロセスの番号::from保存した番号(self.プロセスの番号),
            ポート番号::try_new(self.前に出す頼みのポート)?,
        ))
    }

    pub(super) fn from連絡先(連絡先: &ランチャーの連絡先) -> Self {
        Self {
            リリースバージョン: 読み書きするバージョン.バージョン().リリースバージョン(),
            開発バージョン: 読み書きするバージョン.バージョン().開発バージョン(),
            プロセスの番号: 連絡先.プロセスの番号().番号(),
            前に出す頼みのポート: 連絡先.前に出す頼みのポート().番号(),
        }
    }

    pub(super) fn try_to内容(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}
