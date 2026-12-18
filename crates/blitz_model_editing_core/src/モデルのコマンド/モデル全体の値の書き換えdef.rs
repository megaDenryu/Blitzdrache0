//! @explain @contract モデル全体の値の書き換え: モデル全体の値へ当てる書き換え。モデル全体の値(名前付きの画像Map・材質Map)の置き換えである。モデル全体の値のコマンドの確認を通った適用と取り消しの両方に使う値である。
//! どの形も書き換えない。当てると、前の値を持つ逆の書き換えが得られる。
//! 注意: 作れるのは、クレートの中のコマンドの確認だけである。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::モデル全体の値の置き換え;
use crate::{名前付きの画像, 名前付きの画像Map, 材質Map, 画像の識別子};

/// @explain @contract モデル全体の値の書き換えとは、モデル全体の値のそれぞれの部品の置き換え(有るか無いか)のことである。モデル全体の値は小さいので丸ごと持つ。どの形も再計算しない。
#[derive(Debug, Clone, PartialEq)]
pub struct モデル全体の値の書き換え {
    置き換え: モデル全体の値の置き換え,
}

impl M不変Data for モデル全体の値の書き換え {}
impl MValueObject for モデル全体の値の書き換え {}

impl モデル全体の値の書き換え {
    // @explain 名前付きの画像Mapだけの置き換え。
    pub(crate) fn from名前付きの画像mapの置き換え(名前付きの画像map: 名前付きの画像Map) -> Self {
        Self {
            置き換え: モデル全体の値の置き換え::from名前付きの画像map(名前付きの画像map),
        }
    }

    // @explain 材質Mapだけの置き換え。
    pub(crate) fn from材質mapの置き換え(材質map: Arc<材質Map>) -> Self {
        Self {
            置き換え: モデル全体の値の置き換え::from材質map(材質map),
        }
    }

    // @explain @purpose 部品の置き換えから作る。逆の書き換えを作るときに使う。
    pub(crate) fn from置き換え(置き換え: モデル全体の値の置き換え) -> Self {
        Self { 置き換え }
    }

    // @explain @purpose 部品の置き換えを取り出す。モデル全体の値へ当てるときに使う。
    pub(crate) fn into置き換え(self) -> モデル全体の値の置き換え {
        self.置き換え
    }

    // @explain @purpose 書き換えが名前付きの画像Mapを置き換える場合、置き換え後の名前付きの画像Mapから、画像を探す。置き換えない書き換えか、置き換えの表に無い画像なら None を返す。画像を消すコマンドの取り消しの材料から、消した画像を探して履歴の項目の大きさを数えるときに使う。
    pub(crate) fn find置き換えにある画像(&self, 画像: 画像の識別子) -> Option<&名前付きの画像> {
        self.置き換え.名前付きの画像map()?.find画像(画像).map(Arc::as_ref)
    }
}
