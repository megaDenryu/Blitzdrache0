//! 試験の準備: 観測した値を順に混ぜる64ビットのFNV-1aのハッシュ。振る舞いの写し取りの期待値はこのハッシュで比べる。

use blitz_math::大域ワールド位置;

/// 64ビットのFNV-1aのハッシュ。観測した値を順に混ぜる。
pub(super) struct 写し取りのハッシュ(pub(super) u64);

impl 写し取りのハッシュ {
    pub(super) fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn 混ぜるバイト列(&mut self, バイト列: &[u8]) {
        for バイト in バイト列 {
            self.0 ^= u64::from(*バイト);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    pub(super) fn 混ぜるu64(&mut self, 値: u64) {
        self.混ぜるバイト列(&値.to_le_bytes());
    }

    pub(super) fn 混ぜるf64(&mut self, 値: f64) {
        self.混ぜるu64(値.to_bits());
    }

    pub(super) fn 混ぜる文字列(&mut self, 文字列: &str) {
        self.混ぜるu64(u64::try_from(文字列.len()).unwrap());
        self.混ぜるバイト列(文字列.as_bytes());
    }

    pub(super) fn 混ぜる大域位置(&mut self, 位置: Option<大域ワールド位置>) {
        let Some(位置) = 位置 else {
            self.混ぜるu64(0);
            return;
        };
        self.混ぜるu64(1);
        self.混ぜるf64(位置.x().値());
        self.混ぜるf64(位置.y().値());
        self.混ぜるf64(位置.z().値());
    }
}
