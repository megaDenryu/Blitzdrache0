//! @explain @purpose 待ち行列がそのフレームに写すと選んだ区画1つと、選んだ範囲(前から何個の区画を、合わせて何バイト写すか)。
//! 写す区画は、書き込み元へ書く断片と、書き込み元へ写した区画(原寸の縮小段へのコピーの元)の2つになる。どちらも同じ`書き込み元の開始位置`を使うため、開始位置は待ち行列が1か所で数えて持たせる。
//! 写した区画が画素を持たないのは、書き込み元へ写した後に待ち行列から区画を外しても、転送を組む側が読み続けられるようにするためである。

use crate::vulkan::allocator::ホスト可視メモリへ書く断片;
use crate::編集する画像def::{編集する画像の中の位置, 編集する画像の区画, 編集する画像の寸法, 編集する画像の識別子};

/// @explain 書き込み元へ写した区画1つ。名指した画像と区画の位置と寸法と、書き込み元の中に詰めて置いた開始位置を持つ。
#[derive(Debug, Clone, Copy)]
pub(super) struct 写した区画 {
    画像: 編集する画像の識別子,
    位置: 編集する画像の中の位置,
    寸法: 編集する画像の寸法,
    書き込み元の開始位置: usize,
}

impl 写した区画 {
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
}

/// @explain そのフレームに写す区画1つ。写した後の区画と、待ち行列が預かっている区画から借りた画素の組である。
#[derive(Debug, Clone, Copy)]
pub(super) struct 写す区画<'a> {
    区画: 写した区画,
    画素: &'a [u8],
}

impl<'a> 写す区画<'a> {
    pub(super) fn from預かっている区画(画像: 編集する画像の識別子, 区画: &'a 編集する画像の区画, 書き込み元の開始位置: usize) -> Self {
        Self {
            区画: 写した区画 {
                画像,
                位置: 区画.位置(),
                寸法: 区画.寸法(),
                書き込み元の開始位置,
            },
            画素: 区画.画素(),
        }
    }

    pub(super) fn to書き込み元へ書く断片(self) -> ホスト可視メモリへ書く断片<'a> {
        ホスト可視メモリへ書く断片::from開始位置とバイト列(self.区画.書き込み元の開始位置, self.画素)
    }

    pub(super) fn to写した区画(self) -> 写した区画 {
        self.区画
    }
}

/// @explain そのフレームに写す範囲。待ち行列の前から`区画の数`個の区画であり、画素の長さの和は`バイト数`である。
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
