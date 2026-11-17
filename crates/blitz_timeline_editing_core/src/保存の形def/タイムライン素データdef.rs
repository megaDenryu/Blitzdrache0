//! タイムラインの保存の形の全体。版の番号と中身の組であり、中身はトラックの並びである。
//!
//! 読むときは、まず版だけを読み、読める版でなければ断る。書くときは、常に今の版で書く。
//! 保存の形の素データはこのクレートの中に閉じる。版を上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{保存の内容, 保存の形の版の番号, 読める保存の形の版の範囲};
use blitz_timeline::{タイムライン, トラックの番号};
use serde::{Deserialize, Serialize};

use super::{タイムラインのreadError, タイムラインの確認Error, トラック素データ};

// このクレートが読める保存の形の版の範囲。保存は常に最新の版で書く。
const 読める版: 読める保存の形の版の範囲 = 読める保存の形の版の範囲::new(保存の形の版の番号::new(1), 保存の形の版の番号::new(1));

#[derive(Serialize, Deserialize)]
pub(super) struct タイムライン素データ {
    版: u32,
    中身: 中身素データ,
}

#[derive(Serialize, Deserialize)]
struct 中身素データ {
    トラックlist: Vec<トラック素データ>,
}

// 版だけを先に読むための見出し。ほかの欄は読み捨てる。
#[derive(Deserialize)]
struct 版の見出し {
    版: u32,
}

impl タイムライン素データ {
    pub(super) fn fromタイムライン(タイムライン: &タイムライン) -> Self {
        Self {
            版: 読める版.最新の版().番号(),
            中身: 中身素データ {
                トラックlist: タイムライン.トラックlist().iter().map(トラック素データ::fromトラック).collect(),
            },
        }
    }

    pub(super) fn try_intoタイムライン(self) -> Result<タイムライン, タイムラインの確認Error> {
        let トラックlist = self
            .中身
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
        let 見出し: 版の見出し = serde_json::from_slice(バイト列).map_err(toタイムラインのreaderror)?;
        読める版.check読める版(保存の形の版の番号::new(見出し.版))?;
        serde_json::from_slice(バイト列).map_err(toタイムラインのreaderror)
    }
}

fn toタイムラインのreaderror(理由: serde_json::Error) -> タイムラインのreadError {
    タイムラインのreadError::JSONとして読めない { 説明: 理由.to_string() }
}
