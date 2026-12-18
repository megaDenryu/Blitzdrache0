//! @explain @contract 自動保存の失敗を通知できるか。失敗を通知した後は、成功するまで通知を抑止する。
use crate::自動保存Error;
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 自動保存の失敗の通知状態 {
    通知できる,
    成功するまで抑止する,
}
impl M不変Data for 自動保存の失敗の通知状態 {}
impl MValueObject for 自動保存の失敗の通知状態 {}

impl 自動保存の失敗の通知状態 {
    pub(crate) fn 結果を受け取る(self, 結果: Result<(), 自動保存Error>) -> (Self, Option<自動保存Error>) {
        match 結果 {
            Ok(()) => (Self::通知できる, None),
            Err(失敗) => match self {
                Self::通知できる => (Self::成功するまで抑止する, Some(失敗)),
                Self::成功するまで抑止する => (Self::成功するまで抑止する, None),
            },
        }
    }
}
