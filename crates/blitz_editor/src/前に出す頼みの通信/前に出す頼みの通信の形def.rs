//! @explain 前に出す頼みの1行のJSONと、頼みの識別子との変換。

use blitz_editor_core::プロジェクトの識別子;

use super::前に出す頼みのread_error::前に出す頼みのreadError;
use super::通信の取り決め;
use blitz_form_version_json::JSONの書き方;

// @explain @contract 頼みの種類。今は「前に出す」だけであり、知らない種類の頼みは読めない頼みとして断る。
#[derive(serde::Serialize, serde::Deserialize)]
enum 頼みの種類 {
    #[serde(rename = "前に出す")]
    前に出す,
}

/// @proof 前に出す頼みの通信の形とは、頼みの種類と、頼む相手のプロジェクトの識別子(無いこともある)を持つ、1行のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 前に出す頼みの通信の形 {
    #[serde(rename = "頼み")]
    頼み: 頼みの種類,
    #[serde(rename = "識別子")]
    識別子: Option<String>,
}

impl 前に出す頼みの通信の形 {
    pub(super) fn from識別子(識別子: Option<プロジェクトの識別子>) -> Self {
        Self {
            頼み: 頼みの種類::前に出す,
            識別子: 識別子.map(|識別子| 識別子.to表記()),
        }
    }

    /// @explain @contract 改行を含まない1行の内容から読む。保存の形のバージョンを先に確認し、読み書きするバージョンと違えば残りを読まない。
    pub(super) fn try_from_jsonバイト列(jsonバイト列: &[u8]) -> Result<Self, 前に出す頼みのreadError> {
        blitz_form_version_json::try_parse_jsonバイト列(通信の取り決め::読み書きするバージョン, jsonバイト列)
    }

    /// @explain 頼む相手として書かれたプロジェクトの識別子。書かれていなければ無し。
    pub(super) fn try_to識別子(&self) -> Result<Option<プロジェクトの識別子>, 前に出す頼みのreadError> {
        Ok(self.識別子.as_deref().map(プロジェクトの識別子::try_from表記).transpose()?)
    }

    /// @explain 送る1行。JSONの末尾に改行を付ける。
    pub(super) fn try_to1行(&self) -> serde_json::Result<Vec<u8>> {
        blitz_form_version_json::try_to_jsonバイト列(通信の取り決め::読み書きするバージョン, self, JSONの書き方::改行つき1行)
    }
}
