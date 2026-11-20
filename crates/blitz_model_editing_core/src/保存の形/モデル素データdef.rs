//! モデルの保存の形の全体。中身(キー `中身`)は、由来の表・元の形の層・操作の層list・次に発行する層の識別子である。由来の表は、手作業の箱が覚える要素の識別子を、番号で書くための表である。
//!
//! リリースバージョンと開発バージョンの組はこの型に持たせず、共有のクレート `blitz_form_version_json` が扱う。読むときは先に読んで読み書きする組と一致しなければ断り、書くときは常に `読み書きするバージョン` を付ける。
//! 保存の形の素データはこのクレートの中に閉じる。開発バージョンを上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{リリースバージョンの番号, 保存の内容, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_form_version_json::JSONの書き方;
use serde::{Deserialize, Serialize};

use super::{モデルのreadError, モデルの値の確認Error, 元の形の層素データ, 操作の層素データ, 由来の行素データ, 由来の表の書き手, 読んだ由来の表};
use crate::{層の積み重ね, 層の識別子};

// このクレートが読み書きする保存の形のバージョン。
const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(2));

#[derive(Serialize, Deserialize)]
pub(crate) struct モデル素データ {
    #[serde(rename = "中身")]
    本体: モデル本体素データ,
}

#[derive(Serialize, Deserialize)]
struct モデル本体素データ {
    由来の表: Vec<由来の行素データ>,
    元の形の層: 元の形の層素データ,
    操作の層list: Vec<操作の層素データ>,
    次に発行する層の識別子: u32,
}

impl モデル素データ {
    pub(crate) fn from層の積み重ね(積み重ね: &層の積み重ね) -> Self {
        let mut 書き手 = 由来の表の書き手::default();
        let 元の形の層 = 元の形の層素データ::from元の形の層(積み重ね.元の形の層());
        let 操作の層list = 積み重ね.操作の層list().iter().map(|層| 操作の層素データ::from操作の層(層, &mut 書き手)).collect::<Vec<_>>();
        Self {
            本体: モデル本体素データ {
                由来の表: 書き手.into行list(),
                元の形の層,
                操作の層list,
                次に発行する層の識別子: 積み重ね.次に発行する層の識別子().番号(),
            },
        }
    }

    // 値を確認して層の積み重ねを作る。層の積み重ねを作る手段は確認して作る関数だけであり、不変条件を破る内容は断る。
    pub(crate) fn try_into層の積み重ね(self) -> Result<層の積み重ね, モデルの値の確認Error> {
        let モデル本体素データ {
            由来の表,
            元の形の層,
            操作の層list,
            次に発行する層の識別子,
        } = self.本体;
        let 表 = 読んだ由来の表::try_from行list(由来の表)?;
        let 元の形 = 元の形の層.try_into元の形の層()?;
        let 操作の層list = 操作の層list.into_iter().map(|層| 層.try_into操作の層(&表)).collect::<Result<Vec<_>, _>>()?;
        Ok(層の積み重ね::try_from元の形の層と操作の層listと次に発行する層の識別子(
            元の形,
            操作の層list,
            層の識別子::from番号(次に発行する層の識別子),
        )?)
    }

    pub(crate) fn to保存の内容(&self) -> 保存の内容 {
        let バイト列 = blitz_form_version_json::try_to_jsonバイト列(読み書きするバージョン, self, JSONの書き方::改行つき1行).unwrap_or_else(|理由| panic!("モデル素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        保存の内容::new(バイト列)
    }

    pub(crate) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, モデルのreadError> {
        blitz_form_version_json::try_parse_jsonバイト列(読み書きするバージョン, バイト列)
    }
}
