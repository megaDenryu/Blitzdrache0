//! @contract @explain タイムラインの保存の形の全体。トラックの一覧を持つ本体(保存時の JSON のキーは `中身`)である。
//!
//! リリースバージョンと開発バージョンの組は、この型が持たず、共有のクレート `blitz_form_version_json` が、読むときは先に読んで読み書きする組と違えば断り、書くときは常に読み書きする組で付ける。
//! 保存の形の素データはこのクレートの中に閉じる。開発バージョンを上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{アセットの識別子, リリースバージョンの番号, 保存の内容, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_form_version_json::JSONの書き方;
use blitz_timeline::{タイムライン, トラックの番号};
use serde::{Deserialize, Serialize};

use super::{タイムラインのreadError, タイムラインの確認Error, トラック素データ};
use crate::タイムラインのファイル;

// @purpose このクレートが読み書きする保存の形のバージョン。
const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(2));

#[derive(Serialize, Deserialize)]
pub(super) struct タイムライン素データ {
    #[serde(rename = "中身")]
    本体: タイムライン本体素データ,
}

#[derive(Serialize, Deserialize)]
struct タイムライン本体素データ {
    アセットの識別子: Option<String>, // 32桁の小文字の16進表記。識別子を持たないファイルは null である
    トラックlist: Vec<トラック素データ>,
}

impl タイムライン素データ {
    pub(super) fn fromタイムラインのファイル(ファイル: &タイムラインのファイル) -> Self {
        Self {
            本体: タイムライン本体素データ {
                アセットの識別子: ファイル.アセットの識別子().map(|識別子| 識別子.to表記()),
                トラックlist: ファイル.タイムライン().トラックlist().iter().map(トラック素データ::fromトラック).collect(),
            },
        }
    }

    pub(super) fn try_intoタイムラインのファイル(self) -> Result<タイムラインのファイル, タイムラインの確認Error> {
        let 識別子 = self.try_toアセットの識別子()?;
        let トラックlist = self
            .本体
            .トラックlist
            .into_iter()
            .enumerate()
            .map(|(位置, トラック)| トラック.try_intoトラック(トラックの番号::from位置(位置)))
            .collect::<Result<Vec<_>, _>>()?;
        let ファイル = タイムラインのファイル::new(タイムライン::fromトラックlist(トラックlist));
        Ok(match 識別子 {
            Some(識別子) => ファイル.withアセットの識別子(識別子),
            None => ファイル,
        })
    }

    // @explain 保存の形に書いてあるアセットの識別子。書いていなければ無し、表記が正しくなければ断る。
    pub(super) fn try_toアセットの識別子(&self) -> Result<Option<アセットの識別子>, タイムラインの確認Error> {
        self.本体
            .アセットの識別子
            .as_deref()
            .map(|表記| アセットの識別子::try_from表記(表記).map_err(|理由| タイムラインの確認Error::アセットの識別子の表記が正しくない { 理由 }))
            .transpose()
    }

    // @explain アセットの識別子だけを替えた素データ。トラックなどほかの欄は読んだままである。
    pub(super) fn withアセットの識別子(mut self, 識別子: アセットの識別子) -> Self {
        self.本体.アセットの識別子 = Some(識別子.to表記());
        self
    }

    pub(super) fn to保存の内容(&self) -> 保存の内容 {
        let バイト列 = blitz_form_version_json::try_to_jsonバイト列(読み書きするバージョン, self, JSONの書き方::改行つき1行).unwrap_or_else(|理由| panic!("タイムライン素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        保存の内容::new(バイト列)
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, タイムラインのreadError> {
        blitz_form_version_json::try_parse_jsonバイト列(読み書きするバージョン, バイト列)
    }
}
