//! 目録に載る trait の表示名。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use super::空でない文字列def::空でない文字列;
use crate::空でない文字列の生成Error;

/// ゲームの物のtraitの名前とは、目録で利用者へ見せる、1文字以上の trait の表示名のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ゲームの物のtraitの名前(空でない文字列);

impl M不変Data for ゲームの物のtraitの名前 {}
impl MValueObject for ゲームの物のtraitの名前 {}

impl ゲームの物のtraitの名前 {
    /// 空でない文字列から作る。
    pub fn try_from文字列(文字列: String) -> Result<Self, 空でない文字列の生成Error> {
        空でない文字列::try_from文字列(文字列).map(Self)
    }

    /// 中身の文字列。
    pub fn as文字列(&self) -> &str {
        self.0.as文字列()
    }
}
