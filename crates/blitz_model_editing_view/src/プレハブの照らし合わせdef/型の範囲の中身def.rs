//! @explain @purpose @see 型の範囲の中身: 型を持つゲームオブジェクト1つの型の範囲に入るすべてのゲームオブジェクトについて、範囲の中で各種類のコンポーネントを持つゲームオブジェクトの数と、範囲に直接入れ子になった型を、木の1回の走査で数えた値。
//! 型の範囲は、型を持つゲームオブジェクト自身を含む。インスペクターの「配下から集めたもの」の区画が、型の欄の種類2(部分木から集めた物)と種類3(入れ子のゲームの物)の行を描くために読む。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::ゲームの物の型の不変の識別子;
use blitz_prefab_editing_core::コンポーネントKind;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 型の範囲の中身 {
    コンポーネントを持つゲームオブジェクトの数map: BTreeMap<コンポーネントKind, usize>, // 範囲の中で、その種類のコンポーネントを持つゲームオブジェクトの数
    入れ子の型list: Vec<ゲームの物の型の不変の識別子>,                                  // 範囲に直接入れ子になった、型を持つゲームオブジェクトの型
}

impl M不変Data for 型の範囲の中身 {}
impl MValueObject for 型の範囲の中身 {}

impl 型の範囲の中身 {
    pub(super) fn fromコンポーネントの数と入れ子の型(
        コンポーネントを持つゲームオブジェクトの数map: BTreeMap<コンポーネントKind, usize>, 入れ子の型list: Vec<ゲームの物の型の不変の識別子>
    ) -> Self {
        Self {
            コンポーネントを持つゲームオブジェクトの数map,
            入れ子の型list,
        }
    }

    pub(crate) fn コンポーネントを持つゲームオブジェクトの数(&self, 種類: &コンポーネントKind) -> usize {
        self.コンポーネントを持つゲームオブジェクトの数map.get(種類).copied().unwrap_or_default()
    }

    pub(crate) fn 入れ子の型があるか(&self, 型: &ゲームの物の型の不変の識別子) -> bool {
        self.入れ子の型list.contains(型)
    }
}
