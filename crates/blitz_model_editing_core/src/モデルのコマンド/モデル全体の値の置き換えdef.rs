//! モデル全体の値の置き換え: モデルの書き換えが持つ、モデルの骨格・画像の一覧・材質の一覧のそれぞれの置き換え(有るか無いか)。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::{モデルの骨格, 材質の一覧, 画像の一覧};

/// モデル全体の値の置き換えとは、モデルの骨格・画像の一覧・材質の一覧のそれぞれについて、丸ごとの置き換え(有るか無いか)を持つ値のことである。
/// どれも小さい(画像の一覧は画像ごとの `Arc` を高々16個、材質の一覧は `Arc` 1つ)ので丸ごと持つ。当てると、前の値を持つ逆の置き換えが得られる。
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct モデル全体の値の置き換え {
    モデルの骨格: Option<モデルの骨格>,
    画像の一覧: Option<画像の一覧>,
    材質の一覧: Option<Arc<材質の一覧>>,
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

    // 画像の一覧だけの置き換え。
    pub(crate) fn from画像の一覧(画像の一覧: 画像の一覧) -> Self {
        Self {
            画像の一覧: Some(画像の一覧),
            ..Self::default()
        }
    }

    // 材質の一覧だけの置き換え。
    pub(crate) fn from材質の一覧(材質の一覧: Arc<材質の一覧>) -> Self {
        Self {
            材質の一覧: Some(材質の一覧),
            ..Self::default()
        }
    }

    // 3つの部品の置き換えから作る。逆の置き換えを作るときに使う。
    pub(crate) fn from部品(モデルの骨格: Option<モデルの骨格>, 画像の一覧: Option<画像の一覧>, 材質の一覧: Option<Arc<材質の一覧>>) -> Self {
        Self {
            モデルの骨格,
            画像の一覧,
            材質の一覧,
        }
    }

    // モデルの骨格の置き換え。仮の計算で、モデルの骨格のコマンドを仮に当てたモデルの骨格を作るときに使う。
    pub(crate) fn intoモデルの骨格(self) -> Option<モデルの骨格> {
        self.モデルの骨格
    }

    // 3つの部品の置き換えに分ける。モデル全体の値へ当てるときに使う。
    pub(crate) fn into部品(self) -> (Option<モデルの骨格>, Option<画像の一覧>, Option<Arc<材質の一覧>>) {
        (self.モデルの骨格, self.画像の一覧, self.材質の一覧)
    }
}
