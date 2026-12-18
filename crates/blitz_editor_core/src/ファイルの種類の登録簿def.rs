//! @explain @contract @see ファイルの種類の登録簿と、それを組み立てるビルダー。コンポジションルートがビルダーへファイルの種類を1つずつ足し、全部足し終えてから重なりを確認して登録簿にする。
//!
//! 登録簿の不変条件(種類の名前と拡張子が、どの2つの種類の間でも重ならない)は、全部の種類が揃って初めて確認できるため、構築はビルダーを通す(コード規約の「デザインパターンの既定」の、手順を組み立てる形)。
//! 拡張子の重なりを拒むのは、エクスプローラーのファイルの種類の判定と自動保存からの復旧と、呼ぶ側が拡張子から種類の名前を検索する入口が、保存先の拡張子から種類を1つに決めるためである。

use blitz_design::{MValueObject, M不変Data};

use crate::型を消したファイルの種類def::{型を消したファイルの種類, 登録した種類};
use crate::{ファイルの拡張子, ファイルの種類, ファイルの種類の名前};

/// @explain ファイルの種類の登録簿とは、コンポジションルートが登録したファイルの種類を、種類の名前と拡張子が重ならないと確かめて並べたもののことである。
#[derive(Default)]
pub struct ファイルの種類の登録簿 {
    種類list: Vec<Box<dyn 型を消したファイルの種類>>,
}

impl ファイルの種類の登録簿 {
    pub(crate) fn find種類(&self, 種類の名前: &ファイルの種類の名前) -> Option<&(dyn 型を消したファイルの種類 + 'static)> {
        self.種類list.iter().find(|種類| 種類.種類の名前() == 種類の名前).map(|種類| 種類.as_ref())
    }

    pub(crate) fn find拡張子の種類(&self, 拡張子: &ファイルの拡張子) -> Option<&(dyn 型を消したファイルの種類 + 'static)> {
        self.iter種類().find(|種類| 種類.拡張子() == 拡張子)
    }

    pub(crate) fn iter種類(&self) -> impl Iterator<Item = &(dyn 型を消したファイルの種類 + 'static)> {
        self.種類list.iter().map(|種類| 種類.as_ref())
    }
}

/// @explain ファイルの種類の登録簿のビルダーとは、ファイルの種類を1つずつ受け取り、全部受け取った後で重なりを確かめて登録簿を作る、登録簿の組み立ての途中の状態のことである。
#[derive(Default)]
pub struct ファイルの種類の登録簿のビルダー {
    種類list: Vec<Box<dyn 型を消したファイルの種類>>,
}

impl ファイルの種類の登録簿のビルダー {
    /// @explain ファイルの種類を1つ足したビルダー。重なりは `try_into登録簿` が確認する。
    #[must_use]
    pub fn with種類<種類: ファイルの種類>(mut self, 種類: 種類) -> Self {
        self.種類list.push(Box::new(登録した種類::from種類(種類)));
        self
    }

    /// @explain 足した種類の名前と拡張子が重ならないことを確認して、登録簿にする。重なれば、最初に見つけた重なりを返す。
    pub fn try_into登録簿(self) -> Result<ファイルの種類の登録簿, ファイルの種類の登録Error> {
        for (位置, 種類) in self.種類list.iter().enumerate() {
            for 先の種類 in &self.種類list[..位置] {
                if 先の種類.種類の名前() == 種類.種類の名前() {
                    return Err(ファイルの種類の登録Error::種類の名前が重なる {
                        種類の名前: 種類.種類の名前().clone()
                    });
                }
                if 先の種類.拡張子() == 種類.拡張子() {
                    return Err(ファイルの種類の登録Error::拡張子が重なる { 拡張子: *種類.拡張子() });
                }
            }
        }
        Ok(ファイルの種類の登録簿 { 種類list: self.種類list })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ファイルの種類の登録Error {
    #[error("ファイルの種類の名前 {} の種類が2つある", .種類の名前.鍵の表記())]
    種類の名前が重なる {
        種類の名前: ファイルの種類の名前,
    },
    #[error("拡張子 {拡張子} のファイルの種類が2つある")]
    拡張子が重なる {
        拡張子: ファイルの拡張子,
    },
}

impl M不変Data for ファイルの種類の登録Error {}
impl MValueObject for ファイルの種類の登録Error {}
