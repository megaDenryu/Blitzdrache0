//! @explain @purpose ホスト可視のメモリへ1回の写像の中で書くバイト列1つと、その書き込み先の開始位置の組。
//! 別々の所に置いた複数のバイト列(編集する画像の区画の画素など)を1本のバッファへ並べて書くときに、写像と写像の解放を1回で済ませるために使う。

/// @explain 書き込み先の先頭から数えた開始位置と、そこから書くバイト列の組。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ホスト可視メモリへ書く断片<'a> {
    開始位置: usize,
    バイト列: &'a [u8],
}

impl<'a> ホスト可視メモリへ書く断片<'a> {
    pub(crate) fn from開始位置とバイト列(開始位置: usize, バイト列: &'a [u8]) -> Self {
        Self { 開始位置, バイト列 }
    }

    pub(super) fn 開始位置(self) -> usize {
        self.開始位置
    }

    pub(super) fn バイト列(self) -> &'a [u8] {
        self.バイト列
    }
}
