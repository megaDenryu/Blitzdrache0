//! モデル全体の値: モデルのファイルが層の積み重ねの外に持つ、モデルの骨格・名前付きの画像Map・材質Mapの組。どれも層の計算に入らない。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断1。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::モデルのコマンド::モデル全体の値の置き換え;
use crate::{モデルの骨格, 名前付きの画像Map, 材質Map, 材質の識別子, 画像の識別子};

/// モデル全体の値とは、モデルのファイルが層の積み重ねの外に持つ、モデルの骨格・名前付きの画像Map・材質Mapの組のことである。どれも層の計算に入らず、変えても各層を再計算しない。
/// モデルの書き換えは、この3つの置き換えを1つの値(モデル全体の値の置き換え)で持ち、適用はこの3つを揃えて置き換える。2つの値は、3つがどれも等しければ等しい。
#[derive(Debug, Clone)]
pub(crate) struct モデル全体の値 {
    モデルの骨格: モデルの骨格,
    名前付きの画像map: 名前付きの画像Map,
    材質map: Arc<材質Map>,
}

impl M不変Data for モデル全体の値 {}
impl MValueObject for モデル全体の値 {}

impl PartialEq for モデル全体の値 {
    fn eq(&self, 他: &Self) -> bool {
        self.モデルの骨格 == 他.モデルの骨格 && self.名前付きの画像map == 他.名前付きの画像map && (Arc::ptr_eq(&self.材質map, &他.材質map) || self.材質map == 他.材質map)
    }
}

impl モデル全体の値 {
    // モデルの骨格と、空の名前付きの画像Mapと、空の材質Mapの組。
    pub(crate) fn fromモデルの骨格(モデルの骨格: モデルの骨格) -> Self {
        Self {
            モデルの骨格,
            名前付きの画像map: 名前付きの画像Map::default(),
            材質map: Arc::new(材質Map::default()),
        }
    }

    // 3つの部品から作る。保存の形から読むときに使う。部品どうしの参照(材質が指す画像)の整合性は、モデルのファイルを作るときに検査する。
    pub(crate) fn from部品(モデルの骨格: モデルの骨格, 名前付きの画像map: 名前付きの画像Map, 材質map: Arc<材質Map>) -> Self {
        Self {
            モデルの骨格, 名前付きの画像map, 材質map
        }
    }

    // 基本色の画像として、名前付きの画像Mapに無い画像を指す材質と、その画像。識別子の一番小さい材質を返し、無ければ None を返す。
    pub(crate) fn find名前付きの画像mapに無い画像を指す材質(&self) -> Option<(材質の識別子, 画像の識別子)> {
        self.材質map
            .iter材質()
            .find_map(|(識別子, 材質)| 材質.基本色の画像().filter(|画像| self.名前付きの画像map.find画像(*画像).is_none()).map(|画像| (識別子, 画像)))
    }

    pub(crate) fn モデルの骨格(&self) -> &モデルの骨格 {
        &self.モデルの骨格
    }

    pub(crate) fn 名前付きの画像map(&self) -> &名前付きの画像Map {
        &self.名前付きの画像map
    }

    pub(crate) fn 材質map(&self) -> &Arc<材質Map> {
        &self.材質map
    }

    // 置き換えを当てた値と、当てる前へ戻す逆の置き換えを返す。置き換えない部品は、そのまま残し、逆の置き換えにも入れない。
    pub(crate) fn apply置き換え(self, 置き換え: モデル全体の値の置き換え) -> (Self, モデル全体の値の置き換え) {
        let (骨格の置き換え, 名前付きの画像mapの置き換え, 材質mapの置き換え) = 置き換え.into部品();
        let (モデルの骨格, 逆の骨格) = apply部品の置き換え(self.モデルの骨格, 骨格の置き換え);
        let (名前付きの画像map, 逆の名前付きの画像map) = apply部品の置き換え(self.名前付きの画像map, 名前付きの画像mapの置き換え);
        let (材質map, 逆の材質map) = apply部品の置き換え(self.材質map, 材質mapの置き換え);
        (
            Self {
                モデルの骨格, 名前付きの画像map, 材質map
            },
            モデル全体の値の置き換え::from部品(逆の骨格, 逆の名前付きの画像map, 逆の材質map),
        )
    }
}

// 置き換えがあれば、置き換えた後の部品と、逆の置き換え(前の部品)を返す。無ければ、今の部品と None を返す。
fn apply部品の置き換え<部品>(今の部品: 部品, 置き換え: Option<部品>) -> (部品, Option<部品>) {
    match 置き換え {
        Some(新しい部品) => (新しい部品, Some(今の部品)),
        None => (今の部品, None),
    }
}
