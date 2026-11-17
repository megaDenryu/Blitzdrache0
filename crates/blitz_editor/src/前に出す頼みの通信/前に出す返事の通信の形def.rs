//! 前に出す頼みへの返事の1行のJSONと、返事の種類との変換。

use blitz_design::{MValueObject, M不変Data};

use super::前に出す返事のreaderrordef::前に出す返事のreadError;
use super::通信の取り決め;
use crate::保存の形のバージョンの欄::{self, JSONの書き方};

/// 前に出す返事の種類とは、前に出す頼みを受けたエディターが返す答えのことである。頼みの識別子が自分の識別子と同じなら届け先へ届けて「前に出す」を、違えば「識別子が違う」を返す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum 前に出す返事の種類 {
    #[serde(rename = "前に出す")]
    前に出す,
    #[serde(rename = "識別子が違う")]
    識別子が違う,
}

impl M不変Data for 前に出す返事の種類 {}
impl MValueObject for 前に出す返事の種類 {}

/// 前に出す返事の通信の形とは、版と返事の種類を持つ、1行のJSONの形のことである。
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct 前に出す返事の通信の形 {
    #[serde(rename = "版")]
    版: u32,
    #[serde(rename = "返事")]
    返事: 前に出す返事の種類,
}

impl 前に出す返事の通信の形 {
    pub(super) fn from返事(返事: 前に出す返事の種類) -> Self {
        Self {
            版: 通信の取り決め::読める版.最新の版().番号(),
            返事,
        }
    }

    /// 改行を含まない1行の内容から読む。版を先に確かめ、読める範囲の外なら残りを読まない。
    pub(super) fn try_from内容(内容: &[u8]) -> Result<Self, 前に出す返事のreadError> {
        保存の形のバージョンの欄::try_読む(通信の取り決め::読める版, 内容)
    }

    pub(super) fn 返事(&self) -> 前に出す返事の種類 {
        self.返事
    }

    /// 送る1行。JSONの末尾に改行を付ける。
    pub(super) fn try_to1行(&self) -> serde_json::Result<Vec<u8>> {
        保存の形のバージョンの欄::to内容(通信の取り決め::読める版, self, JSONの書き方::改行つき1行)
    }
}
