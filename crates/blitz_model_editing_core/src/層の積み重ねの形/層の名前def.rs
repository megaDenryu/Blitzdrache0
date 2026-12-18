//! @explain 層の名前: 利用者が操作の層に付ける名前。確認して作る。

use blitz_design::{MValueObject, M不変Data};

use crate::利用者が付ける名前def::利用者が付ける名前;
use crate::利用者が付ける名前の生成Error;

/// @explain @contract 層の名前とは、利用者が操作の層に付ける、同じ種類の層が並んでも見分けるための名前のことである。空でなく、64文字以下で、制御文字を含まない。名前は形に効かない。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 層の名前(利用者が付ける名前);

impl M不変Data for 層の名前 {}
impl MValueObject for 層の名前 {}

impl 層の名前 {
    /// @explain @contract 文字列を確認して、層の名前を作る。空か、64文字を超えるか、制御文字を含むなら断る。
    pub fn try_from文字列(文字列: &str) -> Result<Self, 利用者が付ける名前の生成Error> {
        利用者が付ける名前::try_from文字列(文字列).map(Self)
    }

    pub fn 文字列(&self) -> &str {
        self.0.文字列()
    }
}
