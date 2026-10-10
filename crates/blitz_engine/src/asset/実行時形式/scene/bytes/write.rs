//! 版1内容の小数検査と整数のリトルエンディアン書き込み。

use super::super::super::アセットの実行時形式の読み書きError;

pub(crate) struct 書込先(Vec<u8>);

impl 書込先 {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }
    pub(crate) fn 完了する(self) -> Vec<u8> {
        self.0
    }
    pub(crate) fn u8(&mut self, 値: u8) {
        self.0.push(値);
    }
    pub(crate) fn u16(&mut self, 値: u16) {
        self.0.extend_from_slice(&値.to_le_bytes());
    }
    pub(crate) fn u32(&mut self, 値: u32) {
        self.0.extend_from_slice(&値.to_le_bytes());
    }
    pub(crate) fn u64(&mut self, 値: u64) {
        self.0.extend_from_slice(&値.to_le_bytes());
    }
    pub(crate) fn try_f32(&mut self, 値: f32) -> Result<(), アセットの実行時形式の読み書きError> {
        if !値.is_finite() {
            return Err(アセットの実行時形式の読み書きError::非有限小数);
        }
        self.0.extend_from_slice(&値.to_le_bytes());
        Ok(())
    }
    pub(crate) fn try_f64(&mut self, 値: f64) -> Result<(), アセットの実行時形式の読み書きError> {
        if !値.is_finite() {
            return Err(アセットの実行時形式の読み書きError::非有限小数);
        }
        self.0.extend_from_slice(&値.to_le_bytes());
        Ok(())
    }
    pub(crate) fn try_件数(&mut self, 値: usize) -> Result<(), アセットの実行時形式の読み書きError> {
        let 値 = u32::try_from(値).map_err(|_| アセットの実行時形式の読み書きError::件数表現不能)?;
        self.u32(値);
        Ok(())
    }
    pub(crate) fn バイト列(&mut self, 値: &[u8]) {
        self.0.extend_from_slice(値);
    }
}
