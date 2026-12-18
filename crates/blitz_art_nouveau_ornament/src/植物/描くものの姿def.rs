//! @explain 描くものの姿。

use super::{器官の姿, 茎の姿};

/// @explain @purpose 描くものの姿とは、ある時刻に描く茎か器官の姿のことである。描く順(奥行き・層・集めた順)に並べて返す。
/// 借りた見方の `器官の姿` を持つ1回の呼び出しの中だけの値なので、`M不変Data` を付けない。
#[derive(Debug, Clone, Copy)]
pub enum 描くものの姿<'a> {
    /// @explain 茎。層は0で、同じ奥行きの中でいちばん奥に描く。
    茎(茎の姿),
    器官(器官の姿<'a>),
}

impl 描くものの姿<'_> {
    /// @explain 根の茎の番号。小さいほど奥に描く。
    pub const fn 奥行き(&self) -> u32 {
        match self {
            Self::茎(茎) => 茎.奥行き(),
            Self::器官(器官) => 器官.奥行き(),
        }
    }

    /// @explain 重ねる層。茎は0である。
    pub fn 層(&self) -> u32 {
        match self {
            Self::茎(_) => 0,
            Self::器官(器官) => 器官.層(),
        }
    }
}
