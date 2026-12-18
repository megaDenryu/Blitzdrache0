// @explain @see チャンネル素データ: チャンネル1つの保存の形。指す先と、時刻の順のキーフレームの列を持つ。
// 参照: `_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B9。

use serde::{Deserialize, Serialize};

use super::{アニメーションクリップの値の確認Error, キーフレーム素データ, チャンネルの指す先素データ};
use crate::{チャンネル, チャンネルの指す先};

#[derive(Serialize, Deserialize)]
pub(super) struct チャンネル素データ {
    指す先: チャンネルの指す先素データ,
    キーフレームlist: Vec<キーフレーム素データ>,
}

impl チャンネル素データ {
    pub(super) fn from指す先とチャンネル(指す先: チャンネルの指す先, チャンネル: &チャンネル) -> Self {
        Self {
            指す先: チャンネルの指す先素データ::from指す先(指す先),
            キーフレームlist: チャンネル.キーフレームlist().iter().map(キーフレーム素データ::fromキーフレーム).collect(),
        }
    }

    // @explain @contract キーフレームを1つずつ確認し、チャンネルの不変条件(1つ以上持ち、時刻が全部違う)を確認して、指す先とチャンネルの組を作る。
    pub(super) fn try_to指す先とチャンネル(&self) -> Result<(チャンネルの指す先, チャンネル), アニメーションクリップの値の確認Error> {
        let キーフレームlist = self.キーフレームlist.iter().map(キーフレーム素データ::try_toキーフレーム).collect::<Result<Vec<_>, _>>()?;
        Ok((self.指す先.to指す先(), チャンネル::try_fromキーフレームlist(キーフレームlist)?))
    }
}
