//! 前に出す頼みの1行のJSONと、頼みの識別子との変換。

use blitz_editor_core::プロジェクトの識別子;

use super::前に出す頼みのreaderrordef::前に出す頼みのreadError;
use super::通信の取り決め;

// 頼みの種類。今は「前に出す」だけであり、知らない種類の頼みは読めない頼みとして断る。
#[derive(serde::Serialize, serde::Deserialize)]
enum 頼みの種類 {
    #[serde(rename = "前に出す")]
    前に出す,
}

/// 前に出す頼みの通信の形とは、バージョンの組と頼みの種類と、頼む相手のプロジェクトの識別子(無いこともある)を持つ、1行のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 前に出す頼みの通信の形 {
    リリースバージョン: u32,
    開発バージョン: u32,
    #[serde(rename = "頼み")]
    頼み: 頼みの種類,
    #[serde(rename = "識別子")]
    識別子: Option<String>,
}

impl 前に出す頼みの通信の形 {
    pub(super) fn from識別子(識別子: Option<プロジェクトの識別子>) -> Self {
        Self {
            リリースバージョン: 通信の取り決め::読み書きするバージョン.バージョン().リリースバージョン(),
            開発バージョン: 通信の取り決め::読み書きするバージョン.バージョン().開発バージョン(),
            頼み: 頼みの種類::前に出す,
            識別子: 識別子.map(|識別子| 識別子.to表記()),
        }
    }

    /// 改行を含まない1行の内容から読む。バージョンを先に確かめ、読める範囲の外なら残りを読まない。
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, 前に出す頼みのreadError> {
        通信の取り決め::try_parseバージョンつきの内容(内容)
    }

    /// 頼む相手として書かれたプロジェクトの識別子。書かれていなければ無し。
    pub(super) fn try_to識別子(&self) -> Result<Option<プロジェクトの識別子>, 前に出す頼みのreadError> {
        Ok(self.識別子.as_deref().map(プロジェクトの識別子::try_from表記).transpose()?)
    }

    /// 送る1行。JSONの末尾に改行を付ける。
    pub(super) fn try_to1行(&self) -> serde_json::Result<Vec<u8>> {
        通信の取り決め::try_to1行(self)
    }
}
