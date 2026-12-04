//! ゲームの物の型の欄: ゲームの物の型の struct の欄1つの、名前と旧名と、受け取るものと、任意の欄か。Option の欄は任意の欄になる(判断11)。
//! 欄どうしの関係の不変条件を持たないので、目録のファイルへそのまま書く。
//! 注意: この型の形を変えたら、目録の開発バージョンを上げる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{欄が受け取るもの, 欄の名前と旧名};

/// ゲームの物の型の欄とは、ゲームの物の型の struct の欄1つの、名前と旧名と、受け取るものと、任意の欄かの組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ゲームの物の型の欄 {
    名前と旧名: 欄の名前と旧名,
    受け取るもの: 欄が受け取るもの,
    任意か: bool, // Option の欄なら真
}

impl M不変Data for ゲームの物の型の欄 {}
impl MValueObject for ゲームの物の型の欄 {}

impl ゲームの物の型の欄 {
    /// 名前と旧名と受け取るものから作る。必須の(任意でない)欄になる。
    pub fn from名前と旧名と受け取るもの(名前と旧名: 欄の名前と旧名, 受け取るもの: 欄が受け取るもの) -> Self {
        Self {
            名前と旧名, 受け取るもの, 任意か: false
        }
    }

    /// 任意の欄かどうかを指定した値へ置き換えた欄を返す。
    #[must_use]
    pub fn with任意か(self, 任意か: bool) -> Self {
        Self { 任意か, ..self }
    }

    /// 名前と旧名。
    pub fn 名前と旧名(&self) -> &欄の名前と旧名 {
        &self.名前と旧名
    }

    /// 受け取るもの。
    pub fn 受け取るもの(&self) -> &欄が受け取るもの {
        &self.受け取るもの
    }

    /// 任意の欄か。任意の欄は、求めるものが無くても足りない枠にしない。
    pub fn 任意か(&self) -> bool {
        self.任意か
    }
}
