//! バイト列の読み手: ファイル全体のバイト列から、範囲を確かめながら数値と名前を読む。
//!
//! 範囲の外を指す位置と長さは、読まずに型付きの誤りで返す。位置の足し算と型の変換が溢れる場合も同じ誤りである。
//! 数値は PE の形式どおりリトルエンディアンで読む。

use super::dllの名前def::DLLの名前;
use super::peの表の読み取りerrordef::PEの表の読み取りError;

#[derive(Clone, Copy)]
pub(super) struct バイト列の読み手<'バイト列> {
    バイト列: &'バイト列 [u8],
}

impl<'バイト列> バイト列の読み手<'バイト列> {
    pub(super) const fn new(バイト列: &'バイト列 [u8]) -> Self {
        Self { バイト列 }
    }

    /// 位置から長さのバイト数を借りる。範囲がファイルに収まらなければ誤りを返す。
    pub(super) fn try_範囲を借りる(&self, 何を: &'static str, 位置: u64, 長さ: u64) -> Result<&'バイト列 [u8], PEの表の読み取りError> {
        self.範囲を借りる(位置, 長さ).ok_or_else(|| self.範囲の外(何を, 位置, 長さ))
    }

    pub(super) fn try_u16を読む(&self, 何を: &'static str, 位置: u64) -> Result<u16, PEの表の読み取りError> {
        let &[下位, 上位] = self.try_範囲を借りる(何を, 位置, 2)? else {
            return Err(self.範囲の外(何を, 位置, 2));
        };
        Ok(u16::from_le_bytes([下位, 上位]))
    }

    pub(super) fn try_u32を読む(&self, 何を: &'static str, 位置: u64) -> Result<u32, PEの表の読み取りError> {
        let &[第1, 第2, 第3, 第4] = self.try_範囲を借りる(何を, 位置, 4)? else {
            return Err(self.範囲の外(何を, 位置, 4));
        };
        Ok(u32::from_le_bytes([第1, 第2, 第3, 第4]))
    }

    /// 位置から長さのバイトが全部零か。終わりを示す零の項目を見分けるのに使う。
    pub(super) fn try_全部が零か(&self, 何を: &'static str, 位置: u64, 長さ: u64) -> Result<bool, PEの表の読み取りError> {
        Ok(self.try_範囲を借りる(何を, 位置, 長さ)?.iter().all(|バイト| *バイト == 0))
    }

    /// 位置から、零で終わるASCIIの名前を読む。零がファイルの終わりまでに無い名前と、ASCIIでない名前は誤りを返す。
    pub(super) fn try_終わりが零の名前を読む(&self, 何を: &'static str, 位置: u64) -> Result<DLLの名前, PEの表の読み取りError> {
        let 残り = usize::try_from(位置).ok().and_then(|開始| self.バイト列.get(開始..)).ok_or_else(|| self.範囲の外(何を, 位置, 1))?;
        let 長さ = 残り.iter().position(|バイト| *バイト == 0).ok_or(PEの表の読み取りError::名前が終わらない { 何を, 位置 })?;
        let 名前 = std::str::from_utf8(&残り[..長さ]).ok().filter(|名前| 名前.is_ascii()).ok_or(PEの表の読み取りError::名前がASCIIでない { 何を, 位置 })?;
        Ok(DLLの名前::new(名前.to_string()))
    }

    fn 範囲を借りる(&self, 位置: u64, 長さ: u64) -> Option<&'バイト列 [u8]> {
        let 終わり = 位置.checked_add(長さ)?;
        self.バイト列.get(usize::try_from(位置).ok()?..usize::try_from(終わり).ok()?)
    }

    fn 範囲の外(&self, 何を: &'static str, 位置: u64, 長さ: u64) -> PEの表の読み取りError {
        PEの表の読み取りError::範囲の外 {
            何を,
            位置,
            長さ,
            ファイルの大きさ: self.バイト列.len(),
        }
    }
}
