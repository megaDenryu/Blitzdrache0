//! @explain @contract @see 型を受け継いだインスタンスMap: プレハブの木のインスタンスのうち、参照先から型を受け継いだものの、ゲームの物の型の表。照らし合わせと型の範囲の割り当てと参照の欄の候補が、型を受け継いだインスタンスを「型を持つゲームオブジェクト」として数える1か所である。
//! 受け継ぐ型は、層5の止まった所と受け継ぐ型の控えが、インスタンスの値を当てて求めた答えである。この表は、そのうち型を持つと決まったものだけを持ち、型を持たないものと決められないものは載せない。止まった所と受け継ぐ型の控えが1つだけ作って共有し、読む側は複製しない。
//! 参照: `_doc/設計/プレハブの公開パラメータの実装の設計.md` の決め8と契約7の3。

use std::collections::BTreeMap;

use blitz_design::M共有される不変Data;
use blitz_game_catalog::ゲームの物の型の不変の識別子;
use blitz_prefab_editing_core::{ゲームオブジェクト, ゲームオブジェクトの識別子, プレハブの型};

use super::参照の欄が求める型::findゲームの物の型;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct 型を受け継いだインスタンスMap {
    型map: BTreeMap<ゲームオブジェクトの識別子, ゲームの物の型の不変の識別子>, // 型を受け継いだインスタンスだけを載せる
}

impl M共有される不変Data for 型を受け継いだインスタンスMap {}

impl 型を受け継いだインスタンスMap {
    /// @explain インスタンスごとの受け継ぐ型から作る。型を持つと決まったものだけを載せる。
    pub(crate) fn from受け継ぐ型list(受け継ぐ型list: impl IntoIterator<Item = (ゲームオブジェクトの識別子, プレハブの型)>) -> Self {
        Self {
            型map: 受け継ぐ型list.into_iter().filter_map(|(識別子, 型)| 型.find型().map(|型| (識別子, 型.clone()))).collect(),
        }
    }

    /// @explain ゲームオブジェクトが持つ型。Transform付きゲームオブジェクトは自分の型、インスタンスは受け継いだ型である。どちらも無ければ無い。
    pub(crate) fn findゲームの物の型<'a>(&'a self, 識別子: ゲームオブジェクトの識別子, ゲームオブジェクト: &'a ゲームオブジェクト) -> Option<&'a ゲームの物の型の不変の識別子> {
        findゲームの物の型(ゲームオブジェクト).or_else(|| self.型map.get(&識別子))
    }
}
