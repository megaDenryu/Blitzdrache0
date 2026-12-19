//! @purpose 中身のファイルを読めず、地形だけで準備済みになったチャンクの座標と事由。動いている世界がログへ1座標につき1回出せるように、準備済みになったフレームの進行が運ぶ。

use super::チャンクの中身のread_error::チャンクの中身のreadError;
use crate::チャンク座標;

#[derive(Debug)]
pub struct 中身を読めなかったチャンク {
    座標: チャンク座標,
    事由: チャンクの中身のreadError,
}

impl 中身を読めなかったチャンク {
    pub(super) fn from座標と事由(座標: チャンク座標, 事由: チャンクの中身のreadError) -> Self {
        Self { 座標, 事由 }
    }

    pub fn 座標(&self) -> チャンク座標 {
        self.座標
    }

    pub fn 事由(&self) -> &チャンクの中身のreadError {
        &self.事由
    }
}
