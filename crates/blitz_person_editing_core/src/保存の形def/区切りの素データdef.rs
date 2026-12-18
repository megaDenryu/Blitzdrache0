//! @explain 区切りの素データ: 人物定義の区切りの素データ(serde を付けた保存の形の型)が共通に持つ、区切りの組の確認と、組つきの書き方。

use blitz_editor_core::読み書きする保存の形のバージョン;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{人物定義のreadError, 定義した区切り, 組つきで書く区切り};

// @explain 区切りごとに、区切りの名前と、読み書きする組の定数を1つずつ持つ。
pub(super) trait 区切りの素データ: Serialize + DeserializeOwned + Sized {
    const 区切り: 定義した区切り;
    const 組: 読み書きする保存の形のバージョン;

    // @explain @coupled 区切りの値から、区切りの組を確認して素データを読む。組の大小は自分で比べず、層3の確認に任せる。
    fn try_parse値(値: serde_json::Value) -> Result<Self, 人物定義のreadError> {
        let 読んだ組 = blitz_form_version_json::try_parse_json値(&値).map_err(|理由| 人物定義のreadError::区切りの形が違う {
            区切り: Self::区切り, 説明: 理由.to_string()
        })?;
        Self::組.check読み込み可能(読んだ組).map_err(|理由| 人物定義のreadError::区切りのバージョン不一致 { 区切り: Self::区切り, 理由 })?;
        serde_json::from_value(値).map_err(|理由| 人物定義のreadError::区切りの形が違う {
            区切り: Self::区切り, 説明: 理由.to_string()
        })
    }

    // @explain 区切りの組を先頭に並べて書く形。
    fn to組つきの書く形(&self) -> 組つきで書く区切り<'_, Self> {
        組つきで書く区切り::new(Self::組, self)
    }
}
