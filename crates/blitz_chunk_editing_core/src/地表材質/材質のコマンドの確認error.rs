//! @proof @contract 材質のコマンドを今のシーンのファイルへ適用できない理由。ブラシの半径と流量は型が範囲を守るため、ここには現れない。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 材質のコマンドの確認Error {
    #[error("{押し当ての番号}番目の材質の押し当ての中心が世界の外にある")]
    押し当ての中心が世界の外にある {
        /// @explain 外にあった押し当ての、列の中の番号(0から数える)。
        押し当ての番号: usize,
    },
    #[error("材質のコマンドの範囲の区画割りがシーンのファイルの区画割りと違う")]
    範囲が世界の区画割りと違う,
}

impl M不変Data for 材質のコマンドの確認Error {}
impl MValueObject for 材質のコマンドの確認Error {}
