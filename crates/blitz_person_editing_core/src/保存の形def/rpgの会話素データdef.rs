//! RPG の会話の保存の形。

use blitz_editor_core::{リリースバージョンの番号, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use super::{区切りの素データ, 場面素データ, 人物定義のreadError, 定義した区切り};
use crate::人物のRPGの会話;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RPGの会話素データ {
    // 区切りの組の鍵。組は読む前に確かめ済みなので、ここでは読み捨てる。
    #[serde(rename = "リリースバージョン", skip_serializing)]
    _読み捨てるリリースバージョン: Option<IgnoredAny>,
    #[serde(rename = "開発バージョン", skip_serializing)]
    _読み捨てる開発バージョン: Option<IgnoredAny>,
    #[serde(rename = "場面", default)]
    場面list: Vec<場面素データ>,
}

impl 区切りの素データ for RPGの会話素データ {
    const 区切り: 定義した区切り = 定義した区切り::RPGの会話;
    const 組: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(0));
}

impl RPGの会話素データ {
    // 場面が0件なら、区切りを書かないことと同じなので、素データを作らない。
    pub(super) fn from人物のrpgの会話(会話: &人物のRPGの会話) -> Option<Self> {
        if 会話.場面list().is_empty() {
            return None;
        }
        Some(Self {
            _読み捨てるリリースバージョン: None,
            _読み捨てる開発バージョン: None,
            場面list: 会話.場面list().iter().map(場面素データ::from会話の場面).collect(),
        })
    }

    pub(super) fn try_into人物のrpgの会話(self) -> Result<人物のRPGの会話, 人物定義のreadError> {
        let 場面list = self.場面list.into_iter().enumerate().map(|(位置, 場面)| 場面.try_into会話の場面(位置)).collect::<Result<Vec<_>, _>>()?;
        Ok(人物のRPGの会話::new(場面list))
    }
}
