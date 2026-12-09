//! リトルエンディアンのバイト列: WAV の見出しと塊を、位置を指して整数と部分の列として読む。範囲の外を指したときは無しを返し、panic しない。

/// リトルエンディアンのバイト列とは、整数をリトルエンディアンで並べた借りたバイト列のことである。先頭からの位置を指して読む。
#[derive(Debug, Clone, Copy)]
pub(super) struct リトルエンディアンのバイト列<'a> {
    バイト列: &'a [u8],
}

impl<'a> リトルエンディアンのバイト列<'a> {
    /// バイト列を包む。
    pub(super) fn new(バイト列: &'a [u8]) -> Self {
        Self { バイト列 }
    }

    /// 全体のバイト数。
    pub(super) fn 長さ(&self) -> usize {
        self.バイト列.len()
    }

    /// 位置から長さのぶんの部分。足りなければ無し。
    pub(super) fn 部分(&self, 位置: usize, 長さ: usize) -> Option<&'a [u8]> {
        self.バイト列.get(位置..位置.checked_add(長さ)?)
    }

    /// 位置から読んだ16ビットの符号なし整数。足りなければ無し。
    pub(super) fn u16の値(&self, 位置: usize) -> Option<u16> {
        self.部分(位置, 2)?.first_chunk::<2>().map(|バイト| u16::from_le_bytes(*バイト))
    }

    /// 位置から読んだ32ビットの符号なし整数。足りなければ無し。
    pub(super) fn u32の値(&self, 位置: usize) -> Option<u32> {
        self.部分(位置, 4)?.first_chunk::<4>().map(|バイト| u32::from_le_bytes(*バイト))
    }

    /// 位置から読んだ、塊の名前の4バイト。足りなければ無し。
    pub(super) fn 塊の名前(&self, 位置: usize) -> Option<[u8; 4]> {
        self.部分(位置, 4)?.first_chunk::<4>().copied()
    }
}
