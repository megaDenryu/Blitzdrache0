//! コンピュートシェーダーのSPIRVは、ビルド時にコンパイルした静的なバイト列を保持する。

/// コンピュートシェーダーのSPIRVは、他のシェーダー段と区別した静的なSPIR-Vである。
#[repr(transparent)]
pub struct コンピュートシェーダーのSPIRV {
    バイト列: &'static [u8],
}

impl コンピュートシェーダーのSPIRV {
    // 注意: バイト列がSPIR-Vの形をしていなければ、静的値の初期化でコンパイルエラーになる。
    pub(crate) const fn 埋め込みバイト列から生成する(バイト列: &'static [u8]) -> Self {
        Self {
            バイト列: crate::spirvの形の検査::spirvの形を確かめる(バイト列),
        }
    }

    /// このSPIR-Vは、組み立て境界または生成物の検査へバイト列を渡す。
    pub const fn バイト列(&self) -> &'static [u8] {
        self.バイト列
    }
}
