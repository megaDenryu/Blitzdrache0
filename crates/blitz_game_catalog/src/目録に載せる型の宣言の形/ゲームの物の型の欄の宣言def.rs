//! ゲームの物の型の欄の宣言: derive が書く、ゲームの物の型の欄1つの名前と旧名と、受け取るものと、任意の欄か。derive は欄の型(Option・ハンドルの型)と属性から受け取るものと任意かを読む。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームの物の型の欄, 欄が受け取るものの宣言, 欄の名前, 欄の名前と旧名, 目録に載せる型の宣言の変換Error};

/// ゲームの物の型の欄の宣言とは、derive が書いた、ゲームの物の型の欄1つの名前と旧名と受け取るものと任意かの、確かめる前の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲームの物の型の欄の宣言 {
    名前: &'static str,
    旧名list: Vec<&'static str>, // 属性で書いた順
    受け取るもの: 欄が受け取るものの宣言,
    任意か: bool, // Option の欄なら真
}

impl M不変Data for ゲームの物の型の欄の宣言 {}
impl MValueObject for ゲームの物の型の欄の宣言 {}

impl ゲームの物の型の欄の宣言 {
    /// 欄の名前と受け取るものから作る。旧名は持たず、任意の欄でない(必ず要る)欄になる。
    pub fn from名前と受け取るもの(名前: &'static str, 受け取るもの: 欄が受け取るものの宣言) -> Self {
        Self {
            名前,
            旧名list: Vec::new(),
            受け取るもの,
            任意か: false,
        }
    }

    /// 旧名を1つ足した宣言。
    #[must_use]
    pub fn with旧名(mut self, 旧名: &'static str) -> Self {
        self.旧名list.push(旧名);
        self
    }

    /// 任意の欄かを置き換えた宣言。
    #[must_use]
    pub fn with任意か(self, 任意か: bool) -> Self {
        Self { 任意か, ..self }
    }

    // ゲームの物の型の欄へ変える。名前か旧名か相手の識別子が空なら拒む。
    pub(super) fn try_intoゲームの物の型の欄(self) -> Result<ゲームの物の型の欄, 目録に載せる型の宣言の変換Error> {
        let Self {
            名前, 旧名list, 受け取るもの, 任意か
        } = self;
        let mut 名前と旧名 = 欄の名前と旧名::from名前(欄の名前::try_from文字列(名前.to_owned())?);
        for 旧名 in 旧名list {
            名前と旧名 = 名前と旧名.with旧名(欄の名前::try_from文字列(旧名.to_owned())?);
        }
        Ok(ゲームの物の型の欄::from名前と旧名と受け取るもの(名前と旧名, 受け取るもの.try_into欄が受け取るもの()?).with任意か(任意か))
    }
}
