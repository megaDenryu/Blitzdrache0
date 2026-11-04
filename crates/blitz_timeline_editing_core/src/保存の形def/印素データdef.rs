//! 印の保存の形。時刻は時刻のフリックの整数、種類のデータは中身を読まないバイトの並びのまま持つ。

use blitz_timeline::{タイムラインの時刻, トラックの番号, 印, 印の番号, 種類のデータ, 種類の名前};
use serde::{Deserialize, Serialize};

use super::タイムラインの検証Error;

// 種類の名前は、登録されているかを問わず文字列のまま運ぶ。データは1バイトも変えずに運ぶ(判断5)。
#[derive(Serialize, Deserialize)]
pub(super) struct 印素データ {
    時刻: i64,
    種類: Option<String>,
    データ: Vec<u8>,
}

impl 印素データ {
    pub(super) fn from印(印: &印) -> Self {
        Self {
            時刻: 印.時刻().フリック数(),
            種類: 印.種類().map(|名前| 名前.文字列().to_owned()),
            データ: 印.データ().バイト列().to_vec(),
        }
    }

    pub(super) fn try_into印(self, トラック: トラックの番号, 印番号: 印の番号) -> Result<印, タイムラインの検証Error> {
        let 種類 = self
            .種類
            .map(種類の名前::try_from文字列)
            .transpose()
            .map_err(|理由| タイムラインの検証Error::印の種類の名前が使えない { トラック, 印: 印番号, 理由 })?;
        Ok(印::from時刻と種類とデータ(タイムラインの時刻::fromフリック数(self.時刻), 種類, 種類のデータ::fromバイト列(self.データ)))
    }
}
