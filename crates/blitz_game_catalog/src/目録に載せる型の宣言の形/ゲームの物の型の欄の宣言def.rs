//! @explain ゲームの物の型の欄の宣言: derive が書く、ゲームの物の型の欄1つの名前と旧名と、受け取るものと、任意の欄か。derive は欄の型(Option・ハンドルの型)と属性から受け取るものと任意かを読む。

use blitz_design::{MValueObject, M不変Data};

use super::欄の名前と旧名の宣言;
use crate::{ゲームの物の型の欄, 欄が受け取るものの宣言, 目録に載せる型の宣言の変換Error};

/// @proof ゲームの物の型の欄の宣言とは、derive が書いた、ゲームの物の型の欄1つの名前と旧名と受け取るものと任意かの、検査する前の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲームの物の型の欄の宣言 {
    名前と旧名: 欄の名前と旧名の宣言,
    受け取るもの: 欄が受け取るものの宣言,
    任意か: bool, // Option の欄なら真
}

impl M不変Data for ゲームの物の型の欄の宣言 {}
impl MValueObject for ゲームの物の型の欄の宣言 {}

impl ゲームの物の型の欄の宣言 {
    /// @explain 欄の名前と受け取るものから作る。旧名は持たず、任意の欄でない(必ず要る)欄になる。
    pub fn from名前と受け取るもの(名前: &'static str, 受け取るもの: 欄が受け取るものの宣言) -> Self {
        Self {
            名前と旧名: 欄の名前と旧名の宣言::from名前(名前),
            受け取るもの,
            任意か: false,
        }
    }

    #[must_use]
    pub fn with旧名(self, 旧名: &'static str) -> Self {
        Self {
            名前と旧名: self.名前と旧名.with旧名(旧名),
            ..self
        }
    }

    #[must_use]
    pub fn with任意か(self, 任意か: bool) -> Self {
        Self { 任意か, ..self }
    }

    // @explain @contract ゲームの物の型の欄へ変換する。名前か旧名か相手の識別子が空ならエラーを返す。
    pub(super) fn try_intoゲームの物の型の欄(self) -> Result<ゲームの物の型の欄, 目録に載せる型の宣言の変換Error> {
        let Self {
            名前と旧名, 受け取るもの, 任意か
        } = self;
        Ok(ゲームの物の型の欄::from名前と旧名と受け取るもの(名前と旧名.try_into欄の名前と旧名()?, 受け取るもの.try_into欄が受け取るもの()?).with任意か(任意か))
    }
}
