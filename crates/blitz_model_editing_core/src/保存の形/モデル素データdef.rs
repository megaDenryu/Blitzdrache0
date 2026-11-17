//! モデルの保存の形の全体。リリースバージョンと開発バージョンの組と中身の組であり、中身は元の形の層・操作の層List・次に発行する層の識別子である。
//!
//! 読むときは、まず組だけを読み、読み書きする組と違えば断る。書くときは、常に読み書きする組で書く。
//! 保存の形の素データはこのクレートの中に閉じる。開発バージョンを上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{リリースバージョンの番号, 保存の内容, 保存の形のバージョン, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use serde::{Deserialize, Serialize};

use super::{モデルのreadError, モデルの値の確認Error, 元の形の層素データ, 操作の層素データ};
use crate::{層の積み重ね, 層の識別子};

// このクレートが読み書きする保存の形のバージョン。
const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(1));

#[derive(Serialize, Deserialize)]
pub(crate) struct モデル素データ {
    #[serde(default)]
    リリースバージョン: u32,
    #[serde(alias = "版")]
    開発バージョン: u32,
    #[serde(rename = "中身")]
    本体: モデル本体素データ,
}

#[derive(Serialize, Deserialize)]
struct モデル本体素データ {
    元の形の層: 元の形の層素データ,
    操作の層list: Vec<操作の層素データ>,
    次に発行する層の識別子: u32,
}

// 組だけを先に読むための見出し。ほかの欄は読み捨てる。
#[derive(Deserialize)]
struct バージョンの見出し {
    #[serde(default)]
    リリースバージョン: u32,
    #[serde(alias = "版")]
    開発バージョン: u32,
}

impl モデル素データ {
    pub(crate) fn from層の積み重ね(積み重ね: &層の積み重ね) -> Self {
        Self {
            リリースバージョン: 読み書きするバージョン.書き込むバージョン().リリースバージョン().番号(),
            開発バージョン: 読み書きするバージョン.書き込むバージョン().開発バージョン().番号(),
            本体: モデル本体素データ {
                元の形の層: 元の形の層素データ::from元の形の層(積み重ね.元の形の層()),
                操作の層list: 積み重ね.操作の層list().iter().map(操作の層素データ::from操作の層).collect(),
                次に発行する層の識別子: 積み重ね.次に発行する層の識別子().番号(),
            },
        }
    }

    // 値を確認して層の積み重ねを作る。層の積み重ねを作る手段は確認して作る関数だけであり、不変条件を破る内容は断る。
    pub(crate) fn try_into層の積み重ね(self) -> Result<層の積み重ね, モデルの値の確認Error> {
        let 元の形 = self.本体.元の形の層.try_into元の形の層()?;
        let 操作の層list = self.本体.操作の層list.into_iter().map(操作の層素データ::try_into操作の層).collect::<Result<Vec<_>, _>>()?;
        Ok(層の積み重ね::try_from元の形の層と操作の層listと次に発行する層の識別子(
            元の形,
            操作の層list,
            層の識別子::from番号(self.本体.次に発行する層の識別子),
        )?)
    }

    pub(crate) fn to保存の内容(&self) -> 保存の内容 {
        let mut バイト列 = serde_json::to_vec(self).unwrap_or_else(|理由| panic!("モデル素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        バイト列.push(b'\n');
        保存の内容::new(バイト列)
    }

    pub(crate) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, モデルのreadError> {
        let 見出し: バージョンの見出し = serde_json::from_slice(バイト列).map_err(toモデルのreaderror)?;
        let 読んだバージョン = 保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(見出し.リリースバージョン), 開発バージョンの番号::from番号(見出し.開発バージョン));
        読み書きするバージョン.check読み込み可能(読んだバージョン)?;
        serde_json::from_slice(バイト列).map_err(toモデルのreaderror)
    }
}

fn toモデルのreaderror(理由: serde_json::Error) -> モデルのreadError {
    モデルのreadError::JSONとして読めない { 説明: 理由.to_string() }
}
