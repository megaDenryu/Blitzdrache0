//! タイムラインの保存の形の全体。リリースバージョンと開発バージョンの組、およびトラックの一覧を持つ本体(保存の鍵は `中身`)で構成される。
//!
//! 読むときは、まず組だけを読み、読み書きする組と違えば断る。書くときは、常に読み書きする組で書く。
//! 保存の形の素データはこのクレートの中に閉じる。開発バージョンを上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{リリースバージョンの番号, 保存の内容, 保存の形のバージョン, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_timeline::{タイムライン, トラックの番号};
use serde::{Deserialize, Serialize};

use super::{タイムラインのreadError, タイムラインの確認Error, トラック素データ};

// このクレートが読み書きする保存の形のバージョン。
const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(1));

#[derive(Serialize, Deserialize)]
pub(super) struct タイムライン素データ {
    #[serde(default)]
    リリースバージョン: u32,
    #[serde(alias = "版")]
    開発バージョン: u32,
    #[serde(rename = "中身")]
    本体: タイムライン本体素データ,
}

#[derive(Serialize, Deserialize)]
struct タイムライン本体素データ {
    トラックlist: Vec<トラック素データ>,
}

// 組だけを先に読むための見出し。ほかの欄は読み捨てる。
#[derive(Deserialize)]
struct バージョンの見出し {
    #[serde(default)]
    リリースバージョン: u32,
    #[serde(alias = "版")]
    開発バージョン: u32,
}

impl タイムライン素データ {
    pub(super) fn fromタイムライン(タイムライン: &タイムライン) -> Self {
        Self {
            リリースバージョン: 読み書きするバージョン.書き込むバージョン().リリースバージョン().番号(),
            開発バージョン: 読み書きするバージョン.書き込むバージョン().開発バージョン().番号(),
            本体: タイムライン本体素データ {
                トラックlist: タイムライン.トラックlist().iter().map(トラック素データ::fromトラック).collect(),
            },
        }
    }

    pub(super) fn try_intoタイムライン(self) -> Result<タイムライン, タイムラインの確認Error> {
        let トラックlist = self
            .本体
            .トラックlist
            .into_iter()
            .enumerate()
            .map(|(位置, トラック)| トラック.try_intoトラック(トラックの番号::from位置(位置)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(タイムライン::fromトラックlist(トラックlist))
    }

    pub(super) fn to保存の内容(&self) -> 保存の内容 {
        let mut バイト列 = serde_json::to_vec(self).unwrap_or_else(|理由| panic!("タイムライン素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        バイト列.push(b'\n');
        保存の内容::new(バイト列)
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, タイムラインのreadError> {
        let 見出し: バージョンの見出し = serde_json::from_slice(バイト列).map_err(toタイムラインのreaderror)?;
        let 読んだバージョン = 保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(見出し.リリースバージョン), 開発バージョンの番号::from番号(見出し.開発バージョン));
        読み書きするバージョン.check読み込み可能(読んだバージョン)?;
        serde_json::from_slice(バイト列).map_err(toタイムラインのreaderror)
    }
}

fn toタイムラインのreaderror(理由: serde_json::Error) -> タイムラインのreadError {
    タイムラインのreadError::JSONとして読めない { 説明: 理由.to_string() }
}
