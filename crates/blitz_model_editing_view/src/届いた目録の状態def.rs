//! 届いた目録の状態: 層6が読んだ目録の状態を、プレハブを映すパネルへ届けるときの包み。パネルは複製と比較を描画のたびに行うため、目録の状態を共有して持ち、比較は、同じ読み込みから届いた値なら中身を見ずに等しいとし、違う読み込みから届いた値なら中身を比べる。
//! 層6は目録を読み直すたびに新しい包みを作って届けるが、読み直して同じ中身になったときは、パネルの値が変わらないので描き直さない(読み直す操作は、自分で再描画を求め、お知らせも出す)。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::目録;

use crate::目録のファイルのreaderrordef::目録のファイルのreadError;
use crate::目録の状態def::目録の状態;

/// 届いた目録の状態とは、層6が1回の読み込みで作った目録の状態を、複製時のコピーを避けるために共有した値のことである。中身が同じ目録の状態を持つ値どうしは等しい。
#[derive(Debug, Clone)]
pub struct 届いた目録の状態 {
    状態: Arc<目録の状態>,
}

impl M不変Data for 届いた目録の状態 {}
impl MValueObject for 届いた目録の状態 {}

impl PartialEq for 届いた目録の状態 {
    fn eq(&self, 他: &Self) -> bool {
        Arc::ptr_eq(&self.状態, &他.状態) || self.状態 == 他.状態
    }
}

impl 届いた目録の状態 {
    /// 層6が1回の読み込みで作った目録の状態から作る。
    pub fn from目録の状態(状態: 目録の状態) -> Self {
        Self { 状態: Arc::new(状態) }
    }

    /// 届いた目録の状態の中身。
    pub fn 状態(&self) -> &目録の状態 {
        &self.状態
    }

    /// 目録が読めていれば、その目録。読めなかったなら無い。
    pub(crate) fn find読めた目録(&self) -> Option<&目録> {
        match self.状態.as_ref() {
            目録の状態::読めた(目録) => Some(目録),
            目録の状態::読めなかった(_) => None,
        }
    }

    /// 目録が読めなかったなら、その理由。読めたなら無い。
    pub(crate) fn find読めなかった理由(&self) -> Option<&目録のファイルのreadError> {
        match self.状態.as_ref() {
            目録の状態::読めなかった(理由) => Some(理由),
            目録の状態::読めた(_) => None,
        }
    }
}
