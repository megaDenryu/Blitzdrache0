//! 部分木のtakeError: 形を持たない木から部分木を取り出せない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::ゲームオブジェクトの識別子;

/// 部分木のtakeErrorとは、形を持たない木から、名指したゲームオブジェクトを根とする部分木を取り出せない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 部分木のtakeError {
    /// 名指したゲームオブジェクトが木に無い。
    #[error("ゲームオブジェクト{}が無い", .0.番号())]
    ゲームオブジェクトが無い(ゲームオブジェクトの識別子),
    /// 木の根は取り出せない。
    #[error("木の根は取り出せない")]
    根は取り出せない,
}

impl M不変Data for 部分木のtakeError {}
impl MValueObject for 部分木のtakeError {}
