//! @explain コンピュートシェーダーのSPIRVは、ビルド時にコンパイルした静的なバイト列を保持する。

#[repr(transparent)]
pub struct コンピュートシェーダーのSPIRV {
    バイト列: &'static [u8],
}

impl コンピュートシェーダーのSPIRV {
    // @contract 注意: バイト列がSPIR-Vの形をしていなければ、静的値の初期化でコンパイルエラーになる。
    pub(crate) const fn from埋め込みバイト列(バイト列: &'static [u8]) -> Self {
        Self {
            バイト列: crate::spirvの形の検査::spirvの形を検査する(バイト列),
        }
    }

    pub const fn バイト列(&self) -> &'static [u8] {
        self.バイト列
    }
}
