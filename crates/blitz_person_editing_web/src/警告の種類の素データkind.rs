//! @explain 警告の種類の素データKind: 場面の警告の3つの種類を、ブラウザへ送る通信の形。

use blitz_person_editing_core::場面の警告;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 警告の種類の素データKind {
    /// @explain 進行の定義の章と時間帯の組のうち、どの場面も合わない組がある。
    当たる場面の無い時点がある,
    /// @explain 後に書いた場面が合うため、どの時点でも選ばれない場面がある。
    選ばれない場面,
    会話が空なのに2回目の会話がある,
}

impl 警告の種類の素データKind {
    pub(crate) fn from警告(警告: &場面の警告<'_>) -> Self {
        match 警告 {
            場面の警告::当たる場面の無い時点がある { .. } => Self::当たる場面の無い時点がある,
            場面の警告::選ばれない場面 { .. } => Self::選ばれない場面,
            場面の警告::会話が空なのに2回目の会話がある { .. } => Self::会話が空なのに2回目の会話がある,
        }
    }
}
