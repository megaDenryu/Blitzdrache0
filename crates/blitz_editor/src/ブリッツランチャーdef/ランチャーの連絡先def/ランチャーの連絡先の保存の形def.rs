//! ランチャーの連絡先のJSONと、連絡先の型との変換。

use blitz_editor_core::{保存の形の版の番号, 読める保存の形の版の範囲};
use blitz_editor_gateway::ポート番号;

use super::ランチャーのプロセスの番号def::ランチャーのプロセスの番号;
use super::ランチャーの連絡先;
use super::ランチャーの連絡先のreaderrordef::ランチャーの連絡先のreadError;
use crate::エディターの利用者ごとの設定def::版確認用の保存の形;

const 読める版: 読める保存の形の版の範囲 = 読める保存の形の版の範囲::new(保存の形の版の番号::new(1), 保存の形の版の番号::new(1));

/// ランチャーの連絡先の保存の形とは、版とプロセスの番号と前に出す頼みのポートを持つ、ランチャーの連絡先のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct ランチャーの連絡先の保存の形 {
    #[serde(rename = "版")]
    版: u32,
    #[serde(rename = "プロセスの番号")]
    プロセスの番号: u32,
    #[serde(rename = "前に出す頼みのポート")]
    前に出す頼みのポート: u16,
}

impl ランチャーの連絡先の保存の形 {
    /// 保存した内容から読む。版を先に確かめ、読める範囲の外なら残りを読まない。
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, ランチャーの連絡先のreadError> {
        let 版だけ = 版確認用の保存の形::try_from内容(内容)?;
        読める版.check読める版(版だけ.版())?;
        Ok(serde_json::from_slice(内容)?)
    }

    pub(super) fn try_into連絡先(self) -> Result<ランチャーの連絡先, ランチャーの連絡先のreadError> {
        Ok(ランチャーの連絡先::fromプロセスの番号とポート(
            ランチャーのプロセスの番号::from保存した番号(self.プロセスの番号),
            ポート番号::try_new(self.前に出す頼みのポート)?,
        ))
    }

    pub(super) fn from連絡先(連絡先: &ランチャーの連絡先) -> Self {
        Self {
            版: 読める版.最新の版().番号(),
            プロセスの番号: 連絡先.プロセスの番号().番号(),
            前に出す頼みのポート: 連絡先.前に出す頼みのポート().番号(),
        }
    }

    /// 内容に書かれていたプロセスの番号。
    pub(super) fn プロセスの番号(&self) -> ランチャーのプロセスの番号 {
        ランチャーのプロセスの番号::from保存した番号(self.プロセスの番号)
    }

    pub(super) fn try_to内容(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec_pretty(self)
    }
}
