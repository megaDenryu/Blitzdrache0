//! @explain 点光源の影の入力を生成するときに、世界の宣言を受け付けられない場合を表す型付きエラー。

use blitz_design::M不変Data;
use thiserror::Error;

#[derive(Debug, Clone, Copy, Error, PartialEq)]
pub enum 点光源の影の入力の生成Error {
    #[error("影を落とす点光源の影響半径{影響半径}メートルが、立方体の面の近面{近面}メートル以下である")]
    影響半径が近面以下 { 影響半径: f32, 近面: f32 },
}

impl M不変Data for 点光源の影の入力の生成Error {}
