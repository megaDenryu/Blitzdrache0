//! 材質のreadError: 材質の値を読めなかった理由。

use blitz_design::{MValueObject, M不変Data};

/// 材質のreadErrorとは、glTF の材質の値をエディターの材質の値にできなかった理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 材質のreadError {
    /// 基本色・粗さ・金属度の係数が、0以上1以下の有限値でない。
    #[error("材質「{材質名}」の{欄}の値{値}が、0以上1以下の有限値でない")]
    係数が範囲の外 {
        /// 材質の名前。
        材質名: String,
        /// 範囲の外の欄の名前。
        欄: &'static str,
        /// 範囲の外の値。
        値: f32,
    },
}

impl M不変Data for 材質のreadError {}
impl MValueObject for 材質のreadError {}
