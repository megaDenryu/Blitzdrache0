//! @explain @contract シグナルの保存の形。時刻は時刻のフリックの整数、種類のデータは中身を読まないバイトの並びのまま持つ。

use blitz_timeline::{シグナル, シグナルの番号, タイムラインの時刻, トラックの番号, 種類のデータ, 種類の名前};
use serde::{Deserialize, Serialize};

use super::タイムラインの確認Error;

// @contract 種類の名前は、登録されているかを問わず文字列のまま運ぶ。データは1バイトも変えずに運ぶ(判断5)。
#[derive(Serialize, Deserialize)]
pub(super) struct シグナル素データ {
    時刻: i64,
    種類: Option<String>,
    データ: Vec<u8>,
}

impl シグナル素データ {
    pub(super) fn fromシグナル(シグナル: &シグナル) -> Self {
        Self {
            時刻: シグナル.時刻().フリック数(),
            種類: シグナル.種類().map(|名前| 名前.文字列().to_owned()),
            データ: シグナル.データ().バイト列().to_vec(),
        }
    }

    pub(super) fn try_intoシグナル(self, トラック: トラックの番号, シグナル番号: シグナルの番号) -> Result<シグナル, タイムラインの確認Error> {
        let 種類 = self.種類.map(種類の名前::try_from文字列).transpose().map_err(|理由| タイムラインの確認Error::シグナルの種類の名前が使えない {
            トラック, シグナル: シグナル番号, 理由
        })?;
        Ok(シグナル::from時刻と種類とデータ(タイムラインの時刻::fromフリック数(self.時刻), 種類, 種類のデータ::fromバイト列(self.データ)))
    }
}
