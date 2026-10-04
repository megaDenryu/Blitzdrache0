//! 観測した値を1つの64ビットの数へ畳む指紋。畳み方は FNV-1a(64ビット)であり、足した値の並びが1ビットでも違えば
//! 指紋も違う(衝突の確率は無視できる)。
//!
//! 基準値の試験が共有する道具であり、どの試験の子でもない場所に置く。
//!
//! 浮動小数を比べる演算でなくビット列で畳むのは、作り直しの前後で計算の順序が変わったときに、誤差の範囲で
//! 一致する値を一致と読まないためである。-0.0と0.0も別の値として畳む。
//! Debugの表記で畳むのは、描画層の型が中の値を描画層の外へ見せないためである。浮動小数のDebugの表記は、
//! 値へ戻せる最短の10進表記であり、値ごとに1つに決まる。ツールチェーンは`rust-toolchain.toml`が固定している。

use std::fmt;

const 畳みの初期値: u64 = 0xcbf2_9ce4_8422_2325;
const 畳みの素数: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Copy)]
pub(in crate::app) struct 値の指紋(u64);

impl 値の指紋 {
    pub(in crate::app) fn 始める() -> Self {
        Self(畳みの初期値)
    }

    pub(in crate::app) fn 単精度を足す(self, 値: f32) -> Self {
        self.バイト列を足す(&値.to_bits().to_le_bytes())
    }

    pub(in crate::app) fn 省略できる単精度を足す(self, 値: Option<f32>) -> Self {
        match 値 {
            None => self.整数を足す(0),
            Some(値) => self.整数を足す(1).単精度を足す(値),
        }
    }

    pub(in crate::app) fn 倍精度を足す(self, 値: f64) -> Self {
        self.バイト列を足す(&値.to_bits().to_le_bytes())
    }

    pub(in crate::app) fn 整数を足す(self, 値: u64) -> Self {
        self.バイト列を足す(&値.to_le_bytes())
    }

    pub(in crate::app) fn 表記を足す(self, 値: &impl fmt::Debug) -> Self {
        self.バイト列を足す(format!("{値:?}").as_bytes())
    }

    pub(in crate::app) fn 値(self) -> u64 {
        self.0
    }

    fn バイト列を足す(self, バイト列: &[u8]) -> Self {
        Self(バイト列.iter().fold(self.0, |畳んだ値, バイト| (畳んだ値 ^ u64::from(*バイト)).wrapping_mul(畳みの素数)))
    }
}
