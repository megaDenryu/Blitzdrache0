//! 箱の保存の形。始まりと終わりは時刻のフリックの整数、種類のデータは中身を読まないバイトの並びのまま持つ。

use blitz_timeline::{タイムラインの時刻, トラックの番号, 種類のデータ, 種類の名前, 箱, 箱の区間, 箱の番号};
use serde::{Deserialize, Serialize};

use super::タイムラインの検証Error;

// 種類の名前は、登録されているかを問わず文字列のまま運ぶ。データは1バイトも変えずに運ぶ(判断5)。
#[derive(Serialize, Deserialize)]
pub(super) struct 箱素データ {
    始まり: i64,
    終わり: i64,
    種類: Option<String>,
    データ: Vec<u8>,
}

impl 箱素データ {
    pub(super) fn from箱(箱: &箱) -> Self {
        Self {
            始まり: 箱.区間().始まり().フリック数(),
            終わり: 箱.区間().終わり().フリック数(),
            種類: 箱.種類().map(|名前| 名前.文字列().to_owned()),
            データ: 箱.データ().バイト列().to_vec(),
        }
    }

    pub(super) fn try_into箱(self, トラック: トラックの番号, 箱番号: 箱の番号) -> Result<箱, タイムラインの検証Error> {
        let 区間 = 箱の区間::try_from始まりと終わり(タイムラインの時刻::fromフリック数(self.始まり), タイムラインの時刻::fromフリック数(self.終わり)).map_err(|理由| タイムラインの検証Error::箱の区間が使えない {
            トラック,
            箱: 箱番号,
            理由,
        })?;
        let 種類 = self
            .種類
            .map(種類の名前::try_from文字列)
            .transpose()
            .map_err(|理由| タイムラインの検証Error::箱の種類の名前が使えない { トラック, 箱: 箱番号, 理由 })?;
        Ok(箱::from区間と種類とデータ(区間, 種類, 種類のデータ::fromバイト列(self.データ)))
    }
}
