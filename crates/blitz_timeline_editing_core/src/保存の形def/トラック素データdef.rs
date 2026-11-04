//! トラックの保存の形。箱と印は並びの順のまま持つ(番号は並びの位置であり、順を変えると番号が指す先が変わるため)。

use blitz_timeline::{トラック, トラックの名前, トラックの生成Error, トラックの番号, 印の番号, 種類の名前, 箱の番号};
use serde::{Deserialize, Serialize};

use super::{タイムラインの検証Error, 印素データ, 箱素データ};

#[derive(Serialize, Deserialize)]
pub(super) struct トラック素データ {
    名前: String,
    種類: Option<String>,
    箱list: Vec<箱素データ>,
    印list: Vec<印素データ>,
}

impl トラック素データ {
    pub(super) fn fromトラック(トラック: &トラック) -> Self {
        Self {
            名前: トラック.名前().文字列().to_owned(),
            種類: トラック.種類().map(|名前| 名前.文字列().to_owned()),
            箱list: トラック.箱list().iter().map(箱素データ::from箱).collect(),
            印list: トラック.印list().iter().map(印素データ::from印).collect(),
        }
    }

    pub(super) fn try_intoトラック(self, 位置: トラックの番号) -> Result<トラック, タイムラインの検証Error> {
        let 種類 = self
            .種類
            .map(種類の名前::try_from文字列)
            .transpose()
            .map_err(|理由| タイムラインの検証Error::トラックの種類の名前が使えない { トラック: 位置, 理由 })?;
        let 箱list = self.箱list.into_iter().enumerate().map(|(箱の位置, 箱)| 箱.try_into箱(位置, 箱の番号::from位置(箱の位置))).collect::<Result<Vec<_>, _>>()?;
        let 印list = self.印list.into_iter().enumerate().map(|(印の位置, 印)| 印.try_into印(位置, 印の番号::from位置(印の位置))).collect::<Result<Vec<_>, _>>()?;
        トラック::try_from名前と種類と箱と印(トラックの名前::from文字列(self.名前), 種類, 箱list, 印list).map_err(|失敗| match 失敗 {
            トラックの生成Error::箱が重なる { 先の箱, 後の箱 } => タイムラインの検証Error::箱が重なる { トラック: 位置, 先の箱, 後の箱 },
        })
    }
}
