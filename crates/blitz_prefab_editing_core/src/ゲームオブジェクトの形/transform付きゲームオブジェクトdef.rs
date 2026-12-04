//! Transform付きゲームオブジェクト: 親の空間の中のローカル変換を持ち、子を自分の空間に置くゲームオブジェクト。形を持つかどうかは、形のコンポーネントの有無で決める。コンポーネントとゲームの物の型を持てるのは、この種類だけである。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断3、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約8、`任務Bの作戦と境目の契約.md` の契約B1。

use blitz_design::{MValueObject, M不変Data};

use super::ゲームの物の型と参照;
use crate::{ゲームオブジェクトの名前, コンポーネントList, ローカル変換};

/// Transform付きゲームオブジェクトとは、名前・ローカル変換・コンポーネントList・ゲームの物の型と参照を持つゲームオブジェクトの中身のことである。形を持たないものは、子をまとめて動かす軸に使う。
#[derive(Debug, Clone, PartialEq)]
pub struct Transform付きゲームオブジェクト {
    名前: ゲームオブジェクトの名前,
    ローカル変換: ローカル変換,
    コンポーネントlist: コンポーネントList,
    ゲームの物の型と参照: ゲームの物の型と参照,
}

impl M不変Data for Transform付きゲームオブジェクト {}
impl MValueObject for Transform付きゲームオブジェクト {}

impl Transform付きゲームオブジェクト {
    /// 名前とローカル変換とコンポーネントListから作る。ゲームの物の型を持たず、参照も持たない。
    pub fn from名前とローカル変換とコンポーネントlist(名前: ゲームオブジェクトの名前, ローカル変換: ローカル変換, コンポーネントlist: コンポーネントList) -> Self {
        Self {
            名前,
            ローカル変換,
            コンポーネントlist,
            ゲームの物の型と参照: ゲームの物の型と参照::default(),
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

    /// 付けたコンポーネントList。
    pub fn コンポーネントlist(&self) -> &コンポーネントList {
        &self.コンポーネントlist
    }

    /// ゲームの物の型と参照(型の識別子と参照の表)。
    pub fn ゲームの物の型と参照(&self) -> &ゲームの物の型と参照 {
        &self.ゲームの物の型と参照
    }

    /// ローカル変換を置き換えた値。
    #[must_use]
    pub fn withローカル変換(&self, ローカル変換: ローカル変換) -> Self {
        Self { ローカル変換, ..self.clone() }
    }

    /// コンポーネントListを置き換えた値。
    #[must_use]
    pub fn withコンポーネントlist(&self, コンポーネントlist: コンポーネントList) -> Self {
        Self { コンポーネントlist, ..self.clone() }
    }

    /// ゲームの物の型と参照を置き換えた値。
    #[must_use]
    pub fn withゲームの物の型と参照(&self, ゲームの物の型と参照: ゲームの物の型と参照) -> Self {
        Self {
            ゲームの物の型と参照, ..self.clone()
        }
    }

    /// 名前を置き換えた値。
    #[must_use]
    pub fn with名前(&self, 名前: ゲームオブジェクトの名前) -> Self {
        Self { 名前, ..self.clone() }
    }
}
