//! 道具の Web 口の登録簿と、それを組み立てるビルダー。コンポジションルートがビルダーへ道具の Web 口を1つずつ足し、全部足し終えてから重なりを確かめて登録簿にする。
//!
//! 登録簿の不変条件(道具の種類の名前と拡張子が、どの2つの道具の間でも重ならない)は、全部の道具が揃って初めて確かめられるため、構築はビルダーを通す(コード規約の「デザインパターンの既定」の、手順を組み立てる形)。
//! 拡張子の重なりを拒むのは、保存先の一覧と開くが、保存先の拡張子から道具を1つに決めるためである。

#[cfg(test)]
#[path = "道具のweb口の登録簿def/道具のweb口の登録簿足場tests.rs"]
mod 道具のweb口の登録簿足場tests;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::ファイルの拡張子;

use crate::型を消した道具def::{型を消した道具, 登録した道具};
use crate::{道具のWeb口, 道具の種類の名前};

/// 道具の Web 口の登録簿とは、コンポジションルートが登録した道具の Web 口を、道具の種類の名前と拡張子が重ならないと確かめて並べたもののことである。
pub struct 道具のWeb口の登録簿 {
    道具list: Vec<Box<dyn 型を消した道具>>,
}

impl 道具のWeb口の登録簿 {
    pub(crate) fn find道具(&self, 道具の種類の名前: &道具の種類の名前) -> Option<&(dyn 型を消した道具 + 'static)> {
        self.道具list.iter().find(|道具| 道具.道具の種類の名前() == 道具の種類の名前).map(|道具| 道具.as_ref())
    }

    pub(crate) fn iter道具(&self) -> impl Iterator<Item = &(dyn 型を消した道具 + 'static)> {
        self.道具list.iter().map(|道具| 道具.as_ref())
    }
}

/// 道具の Web 口の登録簿のビルダーとは、道具の Web 口を1つずつ受け取り、全部受け取った後で重なりを確かめて登録簿を作る、登録簿の組み立ての途中の状態のことである。
#[derive(Default)]
pub struct 道具のWeb口の登録簿のビルダー {
    道具list: Vec<Box<dyn 型を消した道具>>,
}

impl 道具のWeb口の登録簿のビルダー {
    /// 道具の Web 口を1つ足したビルダー。重なりは `try_into登録簿` が確かめる。
    #[must_use]
    pub fn with道具<口: 道具のWeb口>(mut self, 口: 口) -> Self {
        self.道具list.push(Box::new(登録した道具::from口(口)));
        self
    }

    /// 足した道具の種類の名前と拡張子が重ならないことを確かめて、登録簿にする。重なれば、最初に見つけた重なりを返す。
    pub fn try_into登録簿(self) -> Result<道具のWeb口の登録簿, 道具の登録Error> {
        for (位置, 道具) in self.道具list.iter().enumerate() {
            for 先の道具 in &self.道具list[..位置] {
                if 先の道具.道具の種類の名前() == 道具.道具の種類の名前() {
                    return Err(道具の登録Error::道具の種類の名前が重なる {
                        道具の種類の名前: 道具.道具の種類の名前().clone(),
                    });
                }
                if 先の道具.拡張子() == 道具.拡張子() {
                    return Err(道具の登録Error::拡張子が重なる { 拡張子: *道具.拡張子() });
                }
            }
        }
        Ok(道具のWeb口の登録簿 { 道具list: self.道具list })
    }
}

/// 道具の登録Errorとは、道具の Web 口の登録簿を作れない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 道具の登録Error {
    /// 同じ道具の種類の名前の道具が2つある。
    #[error("道具の種類の名前 {道具の種類の名前} の道具が2つある")]
    道具の種類の名前が重なる {
        /// 重なった名前。
        道具の種類の名前: 道具の種類の名前,
    },
    /// 同じ拡張子の道具が2つある。
    #[error("拡張子 {拡張子} の道具が2つある")]
    拡張子が重なる {
        /// 重なった拡張子。
        拡張子: ファイルの拡張子,
    },
}

impl M不変Data for 道具の登録Error {}
impl MValueObject for 道具の登録Error {}
