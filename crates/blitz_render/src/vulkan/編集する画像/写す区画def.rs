//! 待ち行列がそのフレームに写すと選んだ区画1つと、選んだ範囲(前から何個の区画を、合わせて何バイト写すか)。
//! 写す区画は、書き込み元へ書く断片にも、原寸の縮小段へのコピーにもなる。どちらも同じ`書き込み元の開始位置`を使うため、開始位置は待ち行列が1か所で数えて持たせる。

use crate::vulkan::allocator::ホスト可視メモリへ書く断片;
use crate::編集する画像def::{編集する画像の中の位置, 編集する画像の寸法, 編集する画像の識別子};

/// そのフレームに写す区画1つ。名指した画像と区画の位置と寸法と、待ち行列が預かる画素と、書き込み元の中に詰めて置く開始位置を持つ。
#[derive(Debug, Clone, Copy)]
pub(super) struct 写す区画<'a> {
    画像: 編集する画像の識別子,
    位置: 編集する画像の中の位置,
    寸法: 編集する画像の寸法,
    画素: &'a [u8],
    書き込み元の開始位置: usize,
}

impl<'a> 写す区画<'a> {
    pub(super) fn from預かっている区画(
        画像: 編集する画像の識別子, 位置: 編集する画像の中の位置, 寸法: 編集する画像の寸法, 画素: &'a [u8], 書き込み元の開始位置: usize
    ) -> Self {
        Self {
            画像,
            位置,
            寸法,
            画素,
            書き込み元の開始位置,
        }
    }

    pub(super) fn 画像(self) -> 編集する画像の識別子 {
        self.画像
    }

    pub(super) fn 位置(self) -> 編集する画像の中の位置 {
        self.位置
    }

    pub(super) fn 寸法(self) -> 編集する画像の寸法 {
        self.寸法
    }

    pub(super) fn 書き込み元の開始位置(self) -> usize {
        self.書き込み元の開始位置
    }

    /// 書き込み元へ書く断片。
    pub(super) fn to書き込み元へ書く断片(self) -> ホスト可視メモリへ書く断片<'a> {
        ホスト可視メモリへ書く断片::from開始位置とバイト列(self.書き込み元の開始位置, self.画素)
    }
}

/// そのフレームに写す範囲。待ち行列の前から`区画の数`個の区画であり、画素の長さの和は`バイト数`である。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct 今回写す範囲 {
    区画の数: usize,
    バイト数: usize,
}

impl 今回写す範囲 {
    #[must_use]
    pub(super) fn with区画を1つ足す(self, 区画のバイト数: usize) -> Self {
        Self {
            区画の数: self.区画の数 + 1,
            バイト数: self.バイト数 + 区画のバイト数,
        }
    }

    pub(super) fn 区画の数(self) -> usize {
        self.区画の数
    }

    pub(super) fn バイト数(self) -> usize {
        self.バイト数
    }
}
