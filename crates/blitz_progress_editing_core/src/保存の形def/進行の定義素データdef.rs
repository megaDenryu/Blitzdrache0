//! @explain @purpose 進行の定義のファイルの保存の形の全体。キーは日本語の名前で固定し、Rust の欄の名前を変えても形式が変わらないようにする。

use blitz_editor_core::{保存の内容, 読み書きする保存の形のバージョン};
use blitz_form_version_json::JSONの書き方;
use blitz_progress::{時間帯の名前, 章の名前, 進行の定義};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::{進行の定義のファイル, 進行の定義のファイルのreadError};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 進行の定義素データ {
    #[serde(rename = "リリースバージョン", skip_serializing)]
    _読み捨てるリリースバージョン: Option<IgnoredAny>, // 組のキー。組は読む前に確認済みなので、ここでは読み捨てる。
    #[serde(rename = "開発バージョン", skip_serializing)]
    _読み捨てる開発バージョン: Option<IgnoredAny>,
    #[serde(rename = "章", default)]
    章list: Vec<String>,
    #[serde(rename = "時間帯", default)]
    時間帯list: Vec<String>,
}

impl 進行の定義素データ {
    pub(super) fn from進行の定義(定義: &進行の定義) -> Self {
        Self {
            _読み捨てるリリースバージョン: None,
            _読み捨てる開発バージョン: None,
            章list: 定義.章list().iter().map(|章| 章.文字列().to_owned()).collect(),
            時間帯list: 定義.時間帯list().iter().map(|時間帯| 時間帯.文字列().to_owned()).collect(),
        }
    }

    pub(super) fn to保存の内容(&self, 読み書きするバージョン: 読み書きする保存の形のバージョン) -> 保存の内容 {
        let バイト列 = blitz_form_version_json::try_to_jsonバイト列(読み書きするバージョン, self, JSONの書き方::整形).unwrap_or_else(|理由| panic!("進行の定義素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        保存の内容::new(バイト列)
    }

    // @explain 名前の位置は、一覧の何番目か(1から数える)として失敗の情報に添える。
    pub(super) fn try_into進行の定義のファイル(self) -> Result<進行の定義のファイル, 進行の定義のファイルのreadError> {
        let 章list = self
            .章list
            .into_iter()
            .enumerate()
            .map(|(位置, 名前)| 章の名前::try_new(名前).map_err(|理由| 進行の定義のファイルのreadError::章の名前が正しくない { 何番目: 位置 + 1, 理由 }))
            .collect::<Result<Vec<_>, _>>()?;
        let 時間帯list = self
            .時間帯list
            .into_iter()
            .enumerate()
            .map(|(位置, 名前)| 時間帯の名前::try_new(名前).map_err(|理由| 進行の定義のファイルのreadError::時間帯の名前が正しくない { 何番目: 位置 + 1, 理由 }))
            .collect::<Result<Vec<_>, _>>()?;
        let 定義 = 進行の定義::try_new(章list, 時間帯list).map_err(進行の定義のファイルのreadError::名前が重なる)?;
        Ok(進行の定義のファイル::new(定義))
    }
}
