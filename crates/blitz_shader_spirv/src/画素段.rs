//! 画素段のSPIRVは、ビルド時にコンパイルした静的なバイト列を保持する。

/// 画素段のSPIRVは、他のシェーダー段と区別した静的なSPIR-Vである。
#[repr(transparent)]
pub struct 画素段のSPIRV {
    バイト列: &'static [u8],
}

impl 画素段のSPIRV {
    pub(crate) const fn 埋め込みバイト列から生成する(バイト列: &'static [u8]) -> Self {
        Self { バイト列 }
    }

    /// このSPIR-Vは、組み立て境界または生成物の検査へバイト列を渡す。
    pub const fn バイト列(&self) -> &'static [u8] {
        self.バイト列
    }
}
