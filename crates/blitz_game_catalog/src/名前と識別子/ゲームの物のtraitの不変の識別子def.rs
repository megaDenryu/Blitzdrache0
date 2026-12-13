//! 目録と差し込み口の条件が共有する trait の識別子。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::空でない文字列def::空でない文字列;
use crate::空でない文字列の生成Error;

/// ゲームの物のtraitの不変の識別子とは、trait の名前を変えても変わらない、1文字以上の識別子の文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ゲームの物のtraitの不変の識別子(空でない文字列);

impl M不変Data for ゲームの物のtraitの不変の識別子 {}
impl MValueObject for ゲームの物のtraitの不変の識別子 {}
impl MEntityIdentifier for ゲームの物のtraitの不変の識別子 {}

impl ゲームの物のtraitの不変の識別子 {
    /// 空でない文字列から作る。
    pub fn try_from文字列(文字列: String) -> Result<Self, 空でない文字列の生成Error> {
        空でない文字列::try_from文字列(文字列).map(Self)
    }

    /// 中身の文字列。
    pub fn as文字列(&self) -> &str {
        self.0.as文字列()
    }
}
