//! モデルの保存の形の全体。版の番号と中身の組であり、中身は元の形の層・操作の層の列・次に発行する層の識別子である。
//!
//! 読むときは、まず版だけを読み、読める版でなければ断る。書くときは、常に今の版で書く。
//! 保存の形の素データはこのクレートの中に閉じる。版を上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{保存の内容, 保存の形の版の番号, 読める保存の形の版の範囲};
use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, モデルのreadError, 元の形の層素データ, 操作の層素データ};
use crate::{層の積み重ね, 層の識別子};

// このクレートが読める保存の形の版の範囲。版1だけであり、保存は常に最新の版で書く。
const 読める版: 読める保存の形の版の範囲 = 読める保存の形の版の範囲::new(保存の形の版の番号::new(1), 保存の形の版の番号::new(1));

#[derive(Serialize, Deserialize)]
pub(crate) struct モデル素データ {
    版: u32,
    中身: 中身素データ,
}

#[derive(Serialize, Deserialize)]
struct 中身素データ {
    元の形の層: 元の形の層素データ,
    操作の層list: Vec<操作の層素データ>,
    次に発行する層の識別子: u32,
}

// 版だけを先に読むための見出し。ほかの欄は読み捨てる。
#[derive(Deserialize)]
struct 版の見出し {
    版: u32,
}

impl モデル素データ {
    pub(crate) fn from積み重ね(積み重ね: &層の積み重ね) -> Self {
        Self {
            版: 読める版.最新の版().番号(),
            中身: 中身素データ {
                元の形の層: 元の形の層素データ::from元の形の層(積み重ね.元の形の層()),
                操作の層list: 積み重ね.操作の層list().iter().map(操作の層素データ::from操作の層).collect(),
                次に発行する層の識別子: 積み重ね.次に発行する層の識別子().番号(),
            },
        }
    }

    // 値を検めて積み重ねを作る。積み重ねを作る手段は検めて作る関数だけであり、不変条件を破る内容は断る。
    pub(crate) fn try_into積み重ね(self) -> Result<層の積み重ね, モデルの値の確認Error> {
        let 元の形 = self.中身.元の形の層.try_into元の形の層()?;
        let 操作の層list = self.中身.操作の層list.into_iter().map(操作の層素データ::try_into操作の層).collect::<Result<Vec<_>, _>>()?;
        Ok(層の積み重ね::try_from元の形の層と操作の層listと次に発行する層の識別子(
            元の形,
            操作の層list,
            層の識別子::from番号(self.中身.次に発行する層の識別子),
        )?)
    }

    pub(crate) fn to保存の内容(&self) -> 保存の内容 {
        let mut バイト列 = serde_json::to_vec(self).unwrap_or_else(|理由| panic!("モデル素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        バイト列.push(b'\n');
        保存の内容::new(バイト列)
    }

    pub(crate) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, モデルのreadError> {
        let 見出し: 版の見出し = serde_json::from_slice(バイト列).map_err(toモデルのreaderror)?;
        読める版.check読める版(保存の形の版の番号::new(見出し.版))?;
        serde_json::from_slice(バイト列).map_err(toモデルのreaderror)
    }
}

fn toモデルのreaderror(理由: serde_json::Error) -> モデルのreadError {
    モデルのreadError::JSONとして読めない { 説明: 理由.to_string() }
}
