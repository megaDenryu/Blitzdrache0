//! @explain @see 物語帳の章。表題と意図メモと本文を持つ。
//!
//! 本文を書き換える操作は本文が持ち、章は、表題・意図メモ・本文のどれかだけを替えた章を作る。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md` の「編集ファイルの型と値の型」。

use crate::{ブロック, 意図メモ, 新しいブロック識別子, 本文, 章識別子, 表題};
use blitz_design::{MEntity, M不変Data, M不変Entity};

/// @explain 章とは、物語のひとまとまりのことである。識別子・表題・意図メモ・本文を持つ。本文はブロックを1つも持たないこともある。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 章 {
    識別子: 章識別子,
    表題: 表題,
    意図メモ: 意図メモ,
    本文: 本文,
}

impl M不変Data for 章 {}
impl M不変Entity for 章 {}
impl MEntity for 章 {
    type 識別子 = 章識別子;

    fn 識別子(&self) -> &章識別子 {
        &self.識別子
    }
}

impl 章 {
    /// @explain @coupled 識別子・表題・意図メモ・本文から章を作る。ブロックの識別子が帳の中で重ならないことは物語帳が確認する。
    pub fn new(識別子: 章識別子, 表題: 表題, 意図メモ: 意図メモ, 本文: 本文) -> Self {
        Self { 識別子, 表題, 意図メモ, 本文 }
    }

    // @explain 空の意図メモと、空の地の文のブロック1つを持つ章。章を足すときに作る。
    pub(crate) fn from新しい章(識別子: 章識別子, 表題: 表題, 先頭のブロック: 新しいブロック識別子) -> Self {
        Self::new(識別子, 表題, 意図メモ::default(), 本文::new(vec![ブロック::from識別子の空の地の文(先頭のブロック.into識別子())]))
    }

    pub fn 識別子(&self) -> &章識別子 {
        &self.識別子
    }

    pub fn 表題(&self) -> &表題 {
        &self.表題
    }

    pub fn 意図メモ(&self) -> &意図メモ {
        &self.意図メモ
    }

    pub fn 本文(&self) -> &本文 {
        &self.本文
    }

    // @explain 表題だけを替えた章。
    #[must_use]
    pub(crate) fn with表題(&self, 表題: 表題) -> Self {
        Self {
            識別子: self.識別子.clone(),
            表題,
            意図メモ: self.意図メモ.clone(),
            本文: self.本文.clone(),
        }
    }

    // @explain 意図メモだけを替えた章。
    #[must_use]
    pub(crate) fn with意図メモ(&self, 意図メモ: 意図メモ) -> Self {
        Self {
            識別子: self.識別子.clone(),
            表題: self.表題.clone(),
            意図メモ,
            本文: self.本文.clone(),
        }
    }

    // @explain @coupled 本文だけを替えた章。ブロックの識別子が帳の中で重ならないことは、章を書き換える書き換えを作る `章List` が確認する。
    #[must_use]
    pub(crate) fn with本文(&self, 本文: 本文) -> Self {
        Self {
            識別子: self.識別子.clone(),
            表題: self.表題.clone(),
            意図メモ: self.意図メモ.clone(),
            本文,
        }
    }
}
