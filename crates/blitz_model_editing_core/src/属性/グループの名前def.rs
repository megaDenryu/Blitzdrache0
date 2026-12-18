//! @explain グループの名前: 利用者が付ける、要素の集まりの名前。確認して作る。

use blitz_design::{MValueObject, M不変Data};

use crate::利用者が付ける名前def::利用者が付ける名前;
use crate::利用者が付ける名前の生成Error;

/// @explain @contract グループの名前とは、利用者が付ける、要素の集まりの名前のことである。空でなく、64文字以下で、制御文字を含まない。選択の名前とは別の型であり、選択を予約の名前で表さない。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct グループの名前(利用者が付ける名前);

impl M不変Data for グループの名前 {}
impl MValueObject for グループの名前 {}

impl グループの名前 {
    /// @explain 文字列を確認して、グループの名前を作る。空か、64文字を超えるか、制御文字を含むなら断る。
    pub fn try_from文字列(文字列: &str) -> Result<Self, 利用者が付ける名前の生成Error> {
        利用者が付ける名前::try_from文字列(文字列).map(Self)
    }

    pub fn 文字列(&self) -> &str {
        self.0.文字列()
    }
}
