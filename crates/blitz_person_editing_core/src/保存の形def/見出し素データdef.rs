//! @explain @contract 見出しの保存の形。キーは日本語の名前で固定し、Rust の欄の名前を変えても形式が変わらないようにする。

use blitz_editor_core::{リリースバージョンの番号, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 区切りの素データ, 定義した区切り};
use crate::{人物の名前, 人物の見出し, 人物の識別子, 空でない文字列};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 見出し素データ {
    #[serde(rename = "リリースバージョン", skip_serializing)]
    _読み捨てるリリースバージョン: Option<IgnoredAny>, // 区切りの組のキー。組は読む前に確認済みなので、ここでは読み捨てる。
    #[serde(rename = "開発バージョン", skip_serializing)]
    _読み捨てる開発バージョン: Option<IgnoredAny>,
    #[serde(rename = "キャラのID")]
    キャラのid: String,
    #[serde(rename = "名前")]
    名前: String,
    #[serde(rename = "作者", skip_serializing_if = "Option::is_none")]
    作者: Option<String>,
}

impl 区切りの素データ for 見出し素データ {
    const 区切り: 定義した区切り = 定義した区切り::見出し;
    const 組: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(0));
}

impl 見出し素データ {
    pub(super) fn from見出し(見出し: &人物の見出し) -> Self {
        Self {
            _読み捨てるリリースバージョン: None,
            _読み捨てる開発バージョン: None,
            キャラのid: 見出し.識別子().文字列().to_owned(),
            名前: 見出し.名前().文字列().to_owned(),
            作者: 見出し.作者().map(|作者| 作者.文字列().to_owned()),
        }
    }

    pub(super) fn try_into見出し(self) -> Result<人物の見出し, 人物定義のreadError> {
        let 識別子 = 人物の識別子::try_new(self.キャラのid).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(Self::区切り, "キャラのID", 理由))?;
        let 名前 = 人物の名前::try_new(self.名前).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(Self::区切り, "名前", 理由))?;
        let 見出し = 人物の見出し::new(識別子, 名前);
        match self.作者 {
            Some(作者) => Ok(見出し.with作者(空でない文字列::try_new(作者).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(Self::区切り, "作者", 理由))?)),
            None => Ok(見出し),
        }
    }
}
