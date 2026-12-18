//! @explain 配置への載り方Kind: 人物が暫定の配置ファイルに載っているかの区分。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract 配置への載り方Kindとは、人物の識別子が暫定の配置ファイルの配置に載っているか、載っていないか、配置ファイルを読めなかったかの、3つの区分のことである。配置に載っていない人物は、試遊に出ない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 配置への載り方Kind {
    載っている,
    /// @explain 配置ファイルが無いか、配置ファイルの配置に載っていない。
    載っていない,
    配置ファイルを読めない,
}

impl M不変Data for 配置への載り方Kind {}
impl MValueObject for 配置への載り方Kind {}
