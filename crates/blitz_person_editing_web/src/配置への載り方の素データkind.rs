//! 配置への載り方の素データKind: 人物が暫定の配置ファイルに載っているかを、ブラウザへ送る通信の形。

use blitz_person_editing_core::配置への載り方Kind;
use serde::Serialize;

/// 配置への載り方の素データKindとは、人物が暫定の配置ファイルに、載っているか、載っていないか、配置ファイルを読めなかったかを、ブラウザへ送る通信の形のことである。載っていない人物は試遊に出ない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 配置への載り方の素データKind {
    /// 配置ファイルの配置に載っている。
    載っている,
    /// 配置ファイルが無いか、配置ファイルの配置に載っていない。
    載っていない,
    /// 配置ファイルを読めないので、載っているか分からない。
    配置ファイルを読めない,
}

impl 配置への載り方の素データKind {
    pub(crate) fn from配置への載り方Kind(載り方: 配置への載り方Kind) -> Self {
        match 載り方 {
            配置への載り方Kind::載っている => Self::載っている,
            配置への載り方Kind::載っていない => Self::載っていない,
            配置への載り方Kind::配置ファイルを読めない => Self::配置ファイルを読めない,
        }
    }
}
