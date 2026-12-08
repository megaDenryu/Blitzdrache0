//! タイムラインの保存の形の全体。トラックlistを持つ本体(保存の鍵は `中身`)である。
//!
//! リリースバージョンと開発バージョンの組は、この型が持たず、共有のクレート `blitz_form_version_json` が、読むときは先に読んで読み書きする組と違えば断り、書くときは常に読み書きする組で付ける。
//! 保存の形の素データはこのクレートの中に閉じる。開発バージョンを上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{リリースバージョンの番号, 保存の内容, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_form_version_json::JSONの書き方;
use blitz_timeline::{タイムライン, トラックの番号};
use serde::{Deserialize, Serialize};

use super::{タイムラインのreadError, タイムラインの確認Error, トラック素データ};

// このクレートが読み書きする保存の形のバージョン。
const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(1));

#[derive(Serialize, Deserialize)]
pub(super) struct タイムライン素データ {
    #[serde(rename = "中身")]
    本体: タイムライン本体素データ,
}

#[derive(Serialize, Deserialize)]
struct タイムライン本体素データ {
    トラックlist: Vec<トラック素データ>,
}

impl タイムライン素データ {
    pub(super) fn fromタイムライン(タイムライン: &タイムライン) -> Self {
        Self {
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
        let バイト列 = blitz_form_version_json::try_to_jsonバイト列(読み書きするバージョン, self, JSONの書き方::改行つき1行).unwrap_or_else(|理由| panic!("タイムライン素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        保存の内容::new(バイト列)
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, タイムラインのreadError> {
        blitz_form_version_json::try_parse_jsonバイト列(読み書きするバージョン, バイト列)
    }
}
