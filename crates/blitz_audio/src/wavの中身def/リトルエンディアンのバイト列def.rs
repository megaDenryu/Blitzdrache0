//! @explain @contract リトルエンディアンのバイト列: WAV の見出しと塊を、位置を指定して整数や部分列として読む。範囲外を指定したときは None を返し、panic しない。

/// @explain リトルエンディアンのバイト列とは、整数をリトルエンディアンで並べたバイト列の参照のことである。先頭からの位置を指定して読む。
#[derive(Debug, Clone, Copy)]
pub(super) struct リトルエンディアンのバイト列<'a> {
    バイト列: &'a [u8],
}

impl<'a> リトルエンディアンのバイト列<'a> {
    pub(super) fn new(バイト列: &'a [u8]) -> Self {
        Self { バイト列 }
    }

    pub(super) fn 長さ(&self) -> usize {
        self.バイト列.len()
    }

    /// @explain 位置から長さのぶんの部分バイト列。足りなければ None。
    pub(super) fn 部分バイト列(&self, 位置: usize, 長さ: usize) -> Option<&'a [u8]> {
        self.バイト列.get(位置..位置.checked_add(長さ)?)
    }

    /// @explain 位置から読んだ16ビットの符号なし整数。足りなければ None。
    pub(super) fn u16の値(&self, 位置: usize) -> Option<u16> {
        self.部分バイト列(位置, 2)?.first_chunk::<2>().map(|バイト| u16::from_le_bytes(*バイト))
    }

    /// @explain 位置から読んだ32ビットの符号なし整数。足りなければ None。
    pub(super) fn u32の値(&self, 位置: usize) -> Option<u32> {
        self.部分バイト列(位置, 4)?.first_chunk::<4>().map(|バイト| u32::from_le_bytes(*バイト))
    }

    /// @explain 位置から読んだ、塊の名前の4バイト。足りなければ None。
    pub(super) fn 塊の名前(&self, 位置: usize) -> Option<[u8; 4]> {
        self.部分バイト列(位置, 4)?.first_chunk::<4>().copied()
    }
}
