//! つながりの保存の形。

use blitz_editor_core::{リリースバージョンの番号, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use super::{つながりの相手素データ, 区切りの素データ, 人物定義のreadError, 定義した区切り};
use crate::人物のつながり;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct つながり素データ {
    // 区切りの組の鍵。組は読む前に確かめ済みなので、ここでは読み捨てる。
    #[serde(rename = "リリースバージョン", skip_serializing)]
    _読み捨てるリリースバージョン: Option<IgnoredAny>,
    #[serde(rename = "開発バージョン", skip_serializing)]
    _読み捨てる開発バージョン: Option<IgnoredAny>,
    #[serde(rename = "相手", default)]
    相手list: Vec<つながりの相手素データ>,
}

impl 区切りの素データ for つながり素データ {
    const 区切り: 定義した区切り = 定義した区切り::つながり;
    const 組: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(0));
}

impl つながり素データ {
    // つながりが0件なら、区切りを書かないことと同じなので、素データを作らない。
    pub(super) fn from人物のつながり(つながり: &人物のつながり) -> Option<Self> {
        if つながり.相手list().is_empty() {
            return None;
        }
        Some(Self {
            _読み捨てるリリースバージョン: None,
            _読み捨てる開発バージョン: None,
            相手list: つながり.相手list().iter().map(つながりの相手素データ::fromつながりの相手).collect(),
        })
    }

    pub(super) fn try_into人物のつながり(self) -> Result<人物のつながり, 人物定義のreadError> {
        let 相手list = self.相手list.into_iter().enumerate().map(|(位置, 相手)| 相手.try_intoつながりの相手(位置)).collect::<Result<Vec<_>, _>>()?;
        Ok(人物のつながり::new(相手list))
    }
}
