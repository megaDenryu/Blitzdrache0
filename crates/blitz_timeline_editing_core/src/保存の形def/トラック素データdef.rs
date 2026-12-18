//! @contract トラックの保存の形。クリップとシグナルは並びの順のまま持つ(番号は並びの位置であり、順を変えると番号が指す先が変わるため)。

use blitz_timeline::{クリップの番号, シグナルの番号, トラック, トラックの名前, トラックの生成Error, トラックの番号, 種類の名前};
use serde::{Deserialize, Serialize};

use super::{クリップ素データ, シグナル素データ, タイムラインの確認Error};

#[derive(Serialize, Deserialize)]
pub(super) struct トラック素データ {
    名前: String,
    種類: Option<String>,
    クリップlist: Vec<クリップ素データ>,
    シグナルlist: Vec<シグナル素データ>,
}

impl トラック素データ {
    pub(super) fn fromトラック(トラック: &トラック) -> Self {
        Self {
            名前: トラック.名前().文字列().to_owned(),
            種類: トラック.種類().map(|名前| 名前.文字列().to_owned()),
            クリップlist: トラック.クリップlist().iter().map(クリップ素データ::fromクリップ).collect(),
            シグナルlist: トラック.シグナルlist().iter().map(シグナル素データ::fromシグナル).collect(),
        }
    }

    pub(super) fn try_intoトラック(self, 位置: トラックの番号) -> Result<トラック, タイムラインの確認Error> {
        let 種類 = self
            .種類
            .map(種類の名前::try_from文字列)
            .transpose()
            .map_err(|理由| タイムラインの確認Error::トラックの種類の名前が使えない { トラック: 位置, 理由 })?;
        let クリップlist = self
            .クリップlist
            .into_iter()
            .enumerate()
            .map(|(クリップの位置, クリップ)| クリップ.try_intoクリップ(位置, クリップの番号::from位置(クリップの位置)))
            .collect::<Result<Vec<_>, _>>()?;
        let シグナルlist = self
            .シグナルlist
            .into_iter()
            .enumerate()
            .map(|(シグナルの位置, シグナル)| シグナル.try_intoシグナル(位置, シグナルの番号::from位置(シグナルの位置)))
            .collect::<Result<Vec<_>, _>>()?;
        トラック::try_from名前と種類とクリップとシグナル(トラックの名前::from文字列(self.名前), 種類, クリップlist, シグナルlist).map_err(|失敗| match 失敗 {
            トラックの生成Error::クリップが重なる { 先のクリップ, 後のクリップ } => タイムラインの確認Error::クリップが重なる {
                トラック: 位置, 先のクリップ, 後のクリップ
            },
        })
    }
}
