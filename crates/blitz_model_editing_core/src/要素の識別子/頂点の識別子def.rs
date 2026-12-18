//! @proof 頂点の識別子: 頂点を、由来から決まる値で指す。

use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    sync::Arc,
};

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use super::比較済みの組def::比較済みの組;
use super::識別子のハッシュ器def::識別子の鍵;
use crate::{元の形の頂点の位置, 元の要素, 要素の生成操作, 頂点の役, 頂点の由来};

/// @proof @purpose @explain 頂点の識別子とは、頂点を、生成操作・元の要素の列・役の組(由来)で指す値のことである。面の識別子とは別の型であり、取り違えを型が止める。
/// 同じ `Arc` を指す識別子どうしは、中身を見ずに等しいと判定する。ハッシュ値には、由来を生成するときに1度だけ計算して保持している値を使う。
#[derive(Debug, Clone)]
pub struct 頂点の識別子 {
    由来: Arc<頂点の由来>,
}

impl M不変Data for 頂点の識別子 {}
impl MValueObject for 頂点の識別子 {}
impl MEntityIdentifier for 頂点の識別子 {}
impl 識別子の鍵 for 頂点の識別子 {} // ハッシュへ書くのは由来を作るときに計算して持った値だけである

impl PartialEq for 頂点の識別子 {
    fn eq(&self, 他: &Self) -> bool {
        Arc::ptr_eq(&self.由来, &他.由来) || *self.由来 == *他.由来
    }
}

impl Eq for 頂点の識別子 {}

impl PartialOrd for 頂点の識別子 {
    fn partial_cmp(&self, 他: &Self) -> Option<Ordering> {
        Some(self.cmp(他))
    }
}

impl Ord for 頂点の識別子 {
    fn cmp(&self, 他: &Self) -> Ordering {
        // @purpose 同じ `Arc` なら、比較済みの組を作る(16組の配列を埋める)前に等しいと判定する。並べ替えと表の探索で同じ識別子どうしを比べることが多いためである。
        if Arc::ptr_eq(&self.由来, &他.由来) {
            return Ordering::Equal;
        }
        self.由来.比較(&他.由来, &mut 比較済みの組::default())
    }
}

impl Hash for 頂点の識別子 {
    fn hash<H: Hasher>(&self, 状態: &mut H) {
        self.由来.hash(状態);
    }
}

impl 頂点の識別子 {
    pub fn from由来(由来: 頂点の由来) -> Self {
        Self { 由来: Arc::new(由来) }
    }

    /// @proof @contract 元の形の層が作る頂点の識別子。元の要素は無い。
    pub fn from元の形の頂点(生成操作: 要素の生成操作, 位置: 元の形の頂点の位置) -> Self {
        Self::from由来(頂点の由来::from生成操作と元の要素と役(生成操作, Vec::new(), 頂点の役::元の形の頂点(位置)))
    }

    /// @proof @contract 鏡像の層が、元の頂点を写して作る頂点の識別子。元の要素は写した元の頂点1つである。
    pub fn from鏡の像(生成操作: 要素の生成操作, 元の頂点: 頂点の識別子) -> Self {
        Self::from由来(頂点の由来::from生成操作と元の要素と役(生成操作, vec![元の要素::頂点(元の頂点)], 頂点の役::鏡の像))
    }

    pub fn 由来(&self) -> &頂点の由来 {
        &self.由来
    }

    /// @explain @purpose 鏡像の層が映した像の頂点なら、映す前の元の頂点の識別子。像でなければ None を返す。最終結果まで表示が効いている状態で、像の側を押したときに元の側の要素をたどるために使う。
    pub fn 鏡に映す前の頂点(&self) -> Option<&頂点の識別子> {
        match (self.由来.役(), self.由来.元の要素list()) {
            (頂点の役::鏡の像, [元の要素::頂点(元)]) => Some(元),
            _ => None,
        }
    }

    /// @proof 由来の深さ。元の要素をたどる階層の数であり、元の形の層が作った元の要素の無い識別子は0、元の要素を持つ識別子は元の要素の深さの最大値に1を足した値である。
    pub(crate) fn 由来の深さ(&self) -> u32 {
        self.由来.深さ()
    }

    /// @explain 同じ `Arc` を指すなら中身を見ずに等しいとし、そうでなければ由来を比べる。
    pub(super) fn 比較(&self, 他: &Self, 済み: &mut 比較済みの組) -> Ordering {
        if Arc::ptr_eq(&self.由来, &他.由来) {
            return Ordering::Equal;
        }
        self.由来.比較(&他.由来, 済み)
    }
}
