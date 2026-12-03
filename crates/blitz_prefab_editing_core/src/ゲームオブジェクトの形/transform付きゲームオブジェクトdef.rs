//! Transform付きゲームオブジェクト: 親の空間の中のローカル変換を持ち、子を自分の空間に置くゲームオブジェクト。形を持つかどうかは、形のコンポーネントの有無で決める。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断3、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約8。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームオブジェクトの名前, コンポーネントList, ローカル変換};

/// Transform付きゲームオブジェクトとは、名前・ローカル変換・コンポーネントの並びを持つゲームオブジェクトの中身のことである。形を持たないものは、子をまとめて動かす軸に使う。
#[derive(Debug, Clone, PartialEq)]
pub struct Transform付きゲームオブジェクト {
    名前: ゲームオブジェクトの名前,
    ローカル変換: ローカル変換,
    コンポーネントlist: コンポーネントList,
}

impl M不変Data for Transform付きゲームオブジェクト {}
impl MValueObject for Transform付きゲームオブジェクト {}

impl Transform付きゲームオブジェクト {
    /// 名前とローカル変換とコンポーネントの並びから作る。
    pub fn from名前とローカル変換とコンポーネントlist(名前: ゲームオブジェクトの名前, ローカル変換: ローカル変換, コンポーネントlist: コンポーネントList) -> Self {
        Self {
            名前, ローカル変換, コンポーネントlist
        }
    }

    /// 名前。
    pub fn 名前(&self) -> &ゲームオブジェクトの名前 {
        &self.名前
    }

    /// 親の空間でのローカル変換。
    pub fn ローカル変換(&self) -> ローカル変換 {
        self.ローカル変換
    }

    /// 付けたコンポーネントの並び。
    pub fn コンポーネントlist(&self) -> &コンポーネントList {
        &self.コンポーネントlist
    }

    /// ローカル変換を置き換えた値。
    #[must_use]
    pub fn withローカル変換(&self, ローカル変換: ローカル変換) -> Self {
        Self { ローカル変換, ..self.clone() }
    }

    /// コンポーネントの並びを置き換えた値。
    #[must_use]
    pub fn withコンポーネントlist(&self, コンポーネントlist: コンポーネントList) -> Self {
        Self { コンポーネントlist, ..self.clone() }
    }

    /// 名前を置き換えた値。
    #[must_use]
    pub fn with名前(&self, 名前: ゲームオブジェクトの名前) -> Self {
        Self { 名前, ..self.clone() }
    }
}
