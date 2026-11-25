//! モデル全体の値の置き換え: モデルの書き換えが持つ、モデルの骨格・名前付きの画像Map・材質Mapのそれぞれの置き換え(有るか無いか)。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::{モデルの骨格, 名前付きの画像Map, 材質Map};

/// モデル全体の値の置き換えとは、モデルの骨格・名前付きの画像Map・材質Mapのそれぞれについて、丸ごとの置き換え(有るか無いか)を持つ値のことである。
/// どれも小さい(名前付きの画像Mapは画像ごとの `Arc` を高々16個、材質Mapは `Arc` 1つ)ので丸ごと持つ。当てると、前の値を持つ逆の置き換えが得られる。
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct モデル全体の値の置き換え {
    モデルの骨格: Option<モデルの骨格>,
    名前付きの画像map: Option<名前付きの画像Map>,
    材質map: Option<Arc<材質Map>>,
}

impl M不変Data for モデル全体の値の置き換え {}
impl MValueObject for モデル全体の値の置き換え {}

impl モデル全体の値の置き換え {
    // モデルの骨格だけの置き換え。
    pub(crate) fn fromモデルの骨格(モデルの骨格: モデルの骨格) -> Self {
        Self {
            モデルの骨格: Some(モデルの骨格),
            ..Self::default()
        }
    }

    // 名前付きの画像Mapだけの置き換え。
    pub(crate) fn from名前付きの画像map(名前付きの画像map: 名前付きの画像Map) -> Self {
        Self {
            名前付きの画像map: Some(名前付きの画像map),
            ..Self::default()
        }
    }

    // 材質Mapだけの置き換え。
    pub(crate) fn from材質map(材質map: Arc<材質Map>) -> Self {
        Self { 材質map: Some(材質map), ..Self::default() }
    }

    // 3つの部品の置き換えから作る。逆の置き換えを作るときに使う。
    pub(crate) fn from部品(モデルの骨格: Option<モデルの骨格>, 名前付きの画像map: Option<名前付きの画像Map>, 材質map: Option<Arc<材質Map>>) -> Self {
        Self {
            モデルの骨格, 名前付きの画像map, 材質map
        }
    }

    // 3つの部品のどれも置き換えないか。層の積み重ねだけを書き換える操作かどうかを見分けるときに使う。
    pub(crate) fn 何も置き換えないか(&self) -> bool {
        self.モデルの骨格.is_none() && self.名前付きの画像map.is_none() && self.材質map.is_none()
    }

    // 名前付きの画像Mapの置き換え。置き換えなければ None を返す。取り消しの材料が持つ前の名前付きの画像Mapから、消した画像を探すときに使う。
    pub(crate) fn 名前付きの画像map(&self) -> Option<&名前付きの画像Map> {
        self.名前付きの画像map.as_ref()
    }

    // モデルの骨格の置き換え。仮の計算で、モデルの骨格のコマンドを仮に当てたモデルの骨格を作るときに使う。
    pub(crate) fn intoモデルの骨格(self) -> Option<モデルの骨格> {
        self.モデルの骨格
    }

    // 3つの部品の置き換えに分ける。モデル全体の値へ当てるときに使う。
    pub(crate) fn into部品(self) -> (Option<モデルの骨格>, Option<名前付きの画像Map>, Option<Arc<材質Map>>) {
        (self.モデルの骨格, self.名前付きの画像map, self.材質map)
    }
}
