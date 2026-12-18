//! @explain @contract クリップの保存の形。始まりと終わりは時刻のフリックの整数、種類のデータは中身を読まないバイトの並びのまま持つ。

use blitz_timeline::{クリップ, クリップの区間, クリップの番号, タイムラインの時刻, トラックの番号, 種類のデータ, 種類の名前};
use serde::{Deserialize, Serialize};

use super::タイムラインの確認Error;

// @contract 種類の名前は、登録されているかを問わず文字列のまま運ぶ。データは1バイトも変えずに運ぶ(判断5)。
#[derive(Serialize, Deserialize)]
pub(super) struct クリップ素データ {
    始まり: i64,
    終わり: i64,
    種類: Option<String>,
    データ: Vec<u8>,
}

impl クリップ素データ {
    pub(super) fn fromクリップ(クリップ: &クリップ) -> Self {
        Self {
            始まり: クリップ.区間().始まり().フリック数(),
            終わり: クリップ.区間().終わり().フリック数(),
            種類: クリップ.種類().map(|名前| 名前.文字列().to_owned()),
            データ: クリップ.データ().バイト列().to_vec(),
        }
    }

    pub(super) fn try_intoクリップ(self, トラック: トラックの番号, クリップ番号: クリップの番号) -> Result<クリップ, タイムラインの確認Error> {
        let 区間 = クリップの区間::try_from始まりと終わり(タイムラインの時刻::fromフリック数(self.始まり), タイムラインの時刻::fromフリック数(self.終わり)).map_err(|理由| タイムラインの確認Error::クリップの区間が使えない {
            トラック,
            クリップ: クリップ番号,
            理由,
        })?;
        let 種類 = self.種類.map(種類の名前::try_from文字列).transpose().map_err(|理由| タイムラインの確認Error::クリップの種類の名前が使えない {
            トラック, クリップ: クリップ番号, 理由
        })?;
        Ok(クリップ::from区間と種類とデータ(区間, 種類, 種類のデータ::fromバイト列(self.データ)))
    }
}
