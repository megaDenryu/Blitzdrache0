//! @proof @explain @contract @see プレハブの型の材料: プレハブを開かずに型を求めるための、根の子ごとの型の出どころと、公開パラメータの宣言の対象と値の種類。
//! プレハブの今の中身からも、保存の形の先頭データからも作り、同じプレハブなら同じ値になる。プレハブの種類が、層3のアセットの要約としてこの値を答える(要約は中身に `Eq` を求めるので、`Eq` を持つ)。
//! 宣言は、許す範囲の代わりに値の種類だけを持ち、インスタンスが持つ値は、型に効くプレハブの参照だけを持つ。値の適用は、プレハブに対する読み方と同じ `値の適用` を通る。
//! 参照: `_doc/設計/プレハブの公開パラメータの実装の設計.md` の決め4・決め5・契約4の2・4。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの要約;

use super::根の子の型の出どころ;
use crate::値の適用::値の適用;
use crate::{ゲームオブジェクトの識別子, プレハブ, 公開パラメータの値Kind, 公開パラメータの値の表, 公開パラメータの宣言, 公開パラメータの対象, 公開パラメータの識別子};

/// @proof @purpose プレハブの型の材料とは、プレハブ1つの、根の子ごとの型の出どころ(型を持つ Transform付き・型を持たないもの・インスタンスの参照先と値)と、公開パラメータの宣言の対象と値の種類の組のことである。型を求める計算(`プレハブの型の計算`)が、アセットの識別子から取得して使う。
/// 層3のアセットの要約から取り出すときは、`プレハブの型の材料::from要約` を使う。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct プレハブの型の材料 {
    根の子list: Vec<根の子の型の出どころ>, // 兄弟の順
    宣言map: BTreeMap<公開パラメータの識別子, (公開パラメータの対象, 公開パラメータの値Kind)>,
}

impl M不変Data for プレハブの型の材料 {}
impl MValueObject for プレハブの型の材料 {}

impl プレハブの型の材料 {
    /// @explain @contract 層3のアセットの要約から、プレハブの型の材料を取り出す。要約の中身が別の種類の値なら None を返す。
    pub fn from要約(要約: &アセットの要約) -> Option<&Self> {
        要約.as中身::<Self>()
    }

    pub fn fromプレハブ(プレハブ: &プレハブ) -> Self {
        let 木 = プレハブ.木();
        let 根の子list = 木
            .find子list(ゲームオブジェクトの識別子::根)
            .unwrap_or_default()
            .iter()
            .filter_map(|&子| 木.findゲームオブジェクト(子).map(|物| 根の子の型の出どころ::fromゲームオブジェクト(子, 物)))
            .collect();
        Self::from根の子と宣言(根の子list, プレハブ.公開パラメータの宣言の表().values())
    }

    // @explain @coupled 兄弟の順の根の子の型の出どころと、宣言から作る。先頭データの素データから作るときも、ここを通る。
    pub(crate) fn from根の子と宣言<'宣言>(根の子list: Vec<根の子の型の出どころ>, 宣言list: impl IntoIterator<Item = &'宣言 公開パラメータの宣言>) -> Self {
        let 宣言map = 宣言list.into_iter().map(|宣言| (*宣言.識別子(), (宣言.対象().clone(), 宣言.許す範囲().値の種類()))).collect();
        Self { 根の子list, 宣言map }
    }

    pub(super) fn 根の子list(&self) -> &[根の子の型の出どころ] {
        &self.根の子list
    }

    // @explain このプレハブに入ってくる値を、宣言で振り分けた値の適用。
    pub(super) fn calc値の適用(&self, 入ってくる値: &公開パラメータの値の表) -> 値の適用 {
        値の適用::from宣言と入ってくる値(|識別子| self.宣言map.get(&識別子).map(|(対象, 種類)| (対象, *種類)), 入ってくる値)
    }
}
