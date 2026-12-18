//! @explain @contract @purpose @see ゲームの物の型と参照: Transform付きゲームオブジェクトが持つ、ゲームの物の型の不変の識別子(無いこともある)と、エディターで結ぶ参照の欄の名前からゲームオブジェクトを指す値への表。目録を読まずに持つ(契約B1)。
//! 型を置き換えても、型を外しても、参照の表は消さない。要らなくなった値を黙って失わないためである(設計正本の判断11)。外すのは、参照を外す編集と、名指した値を外す編集だけである。
//! 参照の先のゲームオブジェクトが無くても、参照は消さず、書き換えない。見つからない参照は画面が示す(契約B2)。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断3・判断11、`_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B1・契約B2。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::{ゲームの物の型の不変の識別子, ゲームオブジェクトを指す値, 欄の名前};

use crate::ゲームオブジェクトの識別子;

/// @proof @contract ゲームの物の型と参照とは、Transform付きゲームオブジェクトに付けたゲームの物の型の不変の識別子と、参照の欄の名前からゲームオブジェクトを指す値への表のことである。既定の値は、型を持たず参照も無い。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ゲームの物の型と参照 {
    型: Option<ゲームの物の型の不変の識別子>,
    参照map: BTreeMap<欄の名前, ゲームオブジェクトを指す値>,
}

impl M不変Data for ゲームの物の型と参照 {}
impl MValueObject for ゲームの物の型と参照 {}

impl ゲームの物の型と参照 {
    // @explain 型の不変の識別子(無いこともある)と、参照の欄の名前からゲームオブジェクトを指す値への表から作る。保存の形から読むときに使う。
    pub(crate) fn from型と参照map(型: Option<ゲームの物の型の不変の識別子>, 参照map: BTreeMap<欄の名前, ゲームオブジェクトを指す値>) -> Self {
        Self { 型, 参照map }
    }

    /// @explain ゲームの物の型の不変の識別子。型を持たなければ None を返す。
    pub fn 型(&self) -> Option<&ゲームの物の型の不変の識別子> {
        self.型.as_ref()
    }

    /// @explain @contract 参照の欄の名前からゲームオブジェクトを指す値への表。保存してある名前のままであり、型が求めない欄の参照もある。
    pub fn 参照map(&self) -> &BTreeMap<欄の名前, ゲームオブジェクトを指す値> {
        &self.参照map
    }

    // @contract 型を置き換えた値。参照の表は変えない。
    #[must_use]
    pub(crate) fn with型(&self, 型: Option<ゲームの物の型の不変の識別子>) -> Self {
        Self { 型, ..self.clone() }
    }

    // @explain 欄の参照を結んだ値。同じ欄の参照があれば置き換える。
    #[must_use]
    pub(crate) fn with参照を結んだ(&self, 欄: 欄の名前, 先: ゲームオブジェクトを指す値) -> Self {
        let mut 結んだ後 = self.参照map.clone();
        結んだ後.insert(欄, 先);
        Self {
            型: self.型.clone(), 参照map: 結んだ後
        }
    }

    // @explain 欄の参照を外した値。その欄の参照が無ければ None を返す。
    pub(crate) fn with参照を外した(&self, 欄: &欄の名前) -> Option<Self> {
        self.参照map.get(欄)?;
        let mut 外した後 = self.参照map.clone();
        外した後.remove(欄);
        Some(Self {
            型: self.型.clone(), 参照map: 外した後
        })
    }

    // @explain @contract 同じファイルの中を指す参照の先を、渡した対応付けで置き換えた値。部分木を複製するときに、複製の中の先を指す参照を複製の中の新しい先へ付け替えるために使う。対応に無い先とほかのファイルの中を指す参照はそのまま持つ。
    #[must_use]
    pub(crate) fn with参照の先を置き換えた(&self, 置き換え: impl Fn(ゲームオブジェクトの識別子) -> ゲームオブジェクトの識別子) -> Self {
        let 参照map = self
            .参照map
            .iter()
            .map(|(欄, 先)| {
                let 置き換えた先 = ゲームオブジェクトの識別子::from同じファイルの中を指す値(先).map_or_else(|| 先.clone(), |識別子| 置き換え(識別子).to同じファイルの中を指す値());
                (欄.clone(), 置き換えた先)
            })
            .collect();
        Self { 型: self.型.clone(), 参照map }
    }
}
