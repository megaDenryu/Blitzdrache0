//! @explain @purpose 編集ファイル1つを検査して見つけた1件の破れ。形は資産のコンパイラの契約指摘に倣い、位置の型だけを道具が決める。
//! 是正方法を省略できない項目にするのは、読み手が次にどの操作をするかを決められない報告に価値が無いためである。

use blitz_design::{MValueObject, M不変Data};

use crate::{指摘の内容, 是正方法, 重大度};

/// @explain 検査の指摘とは、編集ファイル1つを検査して見つけた1件の破れのことであり、重大度・位置・内容・是正方法の4つを持つ。位置の型は道具が決める。
#[derive(Debug, Clone, PartialEq)]
pub struct 検査の指摘<位置> {
    重大度: 重大度,
    位置: 位置,
    内容: 指摘の内容,
    是正方法: 是正方法,
}

impl<位置: MValueObject> M不変Data for 検査の指摘<位置> {}
impl<位置: MValueObject> MValueObject for 検査の指摘<位置> {}

impl<位置> 検査の指摘<位置> {
    pub fn from重大度と位置と内容と是正方法(重大度: 重大度, 位置: 位置, 内容: 指摘の内容, 是正方法: 是正方法) -> Self {
        Self { 重大度, 位置, 内容, 是正方法 }
    }

    /// @explain 違反か警告か。
    pub fn 重大度(&self) -> 重大度 {
        self.重大度
    }

    pub fn 位置(&self) -> &位置 {
        &self.位置
    }

    pub fn 内容(&self) -> &指摘の内容 {
        &self.内容
    }

    pub fn 是正方法(&self) -> &是正方法 {
        &self.是正方法
    }
}
