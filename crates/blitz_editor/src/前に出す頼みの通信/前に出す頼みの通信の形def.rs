//! 前に出す頼みの1行のJSONと、頼みの識別子との変換。

use blitz_editor_core::{プロジェクトの識別子, 保存の形の版の番号, 読める保存の形の版の範囲};

use super::前に出す頼みの通信のreaderrordef::前に出す頼みの通信のreadError;
use crate::エディターの利用者ごとの設定def::版確認用の保存の形;

const 読める版: 読める保存の形の版の範囲 = 読める保存の形の版の範囲::new(保存の形の版の番号::new(1), 保存の形の版の番号::new(1));

// 頼みの種類。今は「前に出す」だけであり、知らない種類の頼みは読めない頼みとして断る。
#[derive(serde::Serialize, serde::Deserialize)]
enum 頼みの種類 {
    #[serde(rename = "前に出す")]
    前に出す,
}

/// 前に出す頼みの通信の形とは、版と頼みの種類と、頼む相手のプロジェクトの識別子(無いこともある)を持つ、1行のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 前に出す頼みの通信の形 {
    #[serde(rename = "版")]
    版: u32,
    #[serde(rename = "頼み")]
    頼み: 頼みの種類,
    #[serde(rename = "識別子")]
    識別子: Option<String>,
}

impl 前に出す頼みの通信の形 {
    pub(super) fn from識別子(識別子: Option<プロジェクトの識別子>) -> Self {
        Self {
            版: 読める版.最新の版().番号(),
            頼み: 頼みの種類::前に出す,
            識別子: 識別子.map(|識別子| 識別子.to表記()),
        }
    }

    /// 改行を含まない1行の内容から読む。版を先に確かめ、読める範囲の外なら残りを読まない。
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, 前に出す頼みの通信のreadError> {
        let 版だけ = 版確認用の保存の形::try_from内容(内容)?;
        読める版.check読める版(版だけ.版())?;
        Ok(serde_json::from_slice(内容)?)
    }

    /// 頼む相手として書かれたプロジェクトの識別子。書かれていなければ無し。
    pub(super) fn try_to識別子(&self) -> Result<Option<プロジェクトの識別子>, 前に出す頼みの通信のreadError> {
        Ok(self.識別子.as_deref().map(プロジェクトの識別子::try_from表記).transpose()?)
    }

    /// 送る1行。JSONの末尾に改行を付ける。
    pub(super) fn try_to1行(&self) -> serde_json::Result<Vec<u8>> {
        let mut 行 = serde_json::to_vec(self)?;
        行.push(b'\n');
        Ok(行)
    }
}
