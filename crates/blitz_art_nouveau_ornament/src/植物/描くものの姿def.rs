//! 描くものの姿。

use blitz_design::M不変Data;

use super::{器官の姿, 茎の姿};

/// 描くものの姿とは、ある時刻に描く茎か器官の姿のことである。描く順(奥行き・層・集めた順)に並べて返す。
#[derive(Debug, Clone, Copy)]
pub enum 描くものの姿<'a> {
    /// 茎。層は0で、同じ奥行きの中でいちばん奥に描く。
    茎(茎の姿),
    /// 器官。
    器官(器官の姿<'a>),
}

impl M不変Data for 描くものの姿<'_> {}

impl 描くものの姿<'_> {
    /// 根の茎の番号。小さいほど奥に描く。
    pub const fn 奥行き(&self) -> u32 {
        match self {
            Self::茎(茎) => 茎.奥行き(),
            Self::器官(器官) => 器官.奥行き(),
        }
    }

    /// 重ねる層。茎は0である。
    pub fn 層(&self) -> u32 {
        match self {
            Self::茎(_) => 0,
            Self::器官(器官) => 器官.層(),
        }
    }
}
