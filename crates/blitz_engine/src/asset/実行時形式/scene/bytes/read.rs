//! 版1内容を境界外へ進めず、宣言件数の最小バイト数を確保前に検査する。

use super::super::super::アセットの実行時形式の読み書きError;

pub(crate) struct 読取位置<'a>(&'a [u8]);

impl<'a> 読取位置<'a> {
    pub(crate) fn new(バイト列: &'a [u8]) -> Self {
        Self(バイト列)
    }
    pub(crate) fn try_u8(&mut self) -> Result<u8, アセットの実行時形式の読み書きError> {
        Ok(self.try_固定::<1>()?[0])
    }
    pub(crate) fn try_u16(&mut self) -> Result<u16, アセットの実行時形式の読み書きError> {
        Ok(u16::from_le_bytes(self.try_固定()?))
    }
    pub(crate) fn try_u32(&mut self) -> Result<u32, アセットの実行時形式の読み書きError> {
        Ok(u32::from_le_bytes(self.try_固定()?))
    }
    pub(crate) fn try_u64(&mut self) -> Result<u64, アセットの実行時形式の読み書きError> {
        Ok(u64::from_le_bytes(self.try_固定()?))
    }
    pub(crate) fn try_f32(&mut self) -> Result<f32, アセットの実行時形式の読み書きError> {
        let 値 = f32::from_le_bytes(self.try_固定()?);
        if 値.is_finite() { Ok(値) } else { Err(アセットの実行時形式の読み書きError::非有限小数) }
    }
    pub(crate) fn try_f64(&mut self) -> Result<f64, アセットの実行時形式の読み書きError> {
        let 値 = f64::from_le_bytes(self.try_固定()?);
        if 値.is_finite() { Ok(値) } else { Err(アセットの実行時形式の読み書きError::非有限小数) }
    }
    pub(crate) fn try_件数(&mut self, 最小要素長: usize) -> Result<usize, アセットの実行時形式の読み書きError> {
        let 宣言件数 = usize::try_from(self.try_u32()?).map_err(|_| アセットの実行時形式の読み書きError::長さ表現不能)?;
        self.check宣言件数を確保前に(宣言件数, 最小要素長)?;
        Ok(宣言件数)
    }
    /// 件数を1つのu32で持たない形式のための確保前の検査。高さ場のように件数を2つの数の積で持つ形式が、
    /// 積を求めてからこれを呼ぶ。
    pub(crate) fn check宣言件数を確保前に(&self, 宣言件数: usize, 最小要素長: usize) -> Result<(), アセットの実行時形式の読み書きError> {
        let 最小長 = 宣言件数.checked_mul(最小要素長).ok_or(アセットの実行時形式の読み書きError::長さ表現不能)?;
        if 最小長 > self.0.len() {
            return Err(アセットの実行時形式の読み書きError::件数過大 {
                宣言件数, 残りバイト数: self.0.len()
            });
        }
        Ok(())
    }
    pub(crate) fn try_usize(&mut self) -> Result<usize, アセットの実行時形式の読み書きError> {
        usize::try_from(self.try_u32()?).map_err(|_| アセットの実行時形式の読み書きError::長さ表現不能)
    }
    pub(crate) fn try_バイト列(&mut self, 長さ: usize) -> Result<&'a [u8], アセットの実行時形式の読み書きError> {
        let (値, 残り) = self.0.split_at_checked(長さ).ok_or(アセットの実行時形式の読み書きError::内容終端)?;
        self.0 = 残り;
        Ok(値)
    }
    pub(crate) fn check完了(self) -> Result<(), アセットの実行時形式の読み書きError> {
        if self.0.is_empty() { Ok(()) } else { Err(アセットの実行時形式の読み書きError::未読末尾(self.0.len())) }
    }
    fn try_固定<const 長さ: usize>(&mut self) -> Result<[u8; 長さ], アセットの実行時形式の読み書きError> {
        let 値 = self.try_バイト列(長さ)?;
        let mut 結果 = [0; 長さ];
        結果.copy_from_slice(値);
        Ok(結果)
    }
}
