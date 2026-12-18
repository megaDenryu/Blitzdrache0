//! @explain @contract @external バイト列の読み手: ファイル全体のバイト列から、範囲を確かめながら数値と名前を読む。
//!
//! 範囲の外を指す位置と長さは、読まずに型付きエラーで返す。位置の足し算と型の変換が溢れる場合も同じエラーである。
//! 数値は PE の形式どおりリトルエンディアンで読む。

use super::dllの名前def::DLLの名前;
use super::peの表のparse_error::PEの表のparseError;
use super::ファイル上の位置def::ファイル上の位置;
use super::相対仮想アドレスdef::相対仮想アドレス;

#[derive(Clone, Copy)]
pub(super) struct バイト列の読み手<'バイト列> {
    バイト列: &'バイト列 [u8],
}

impl<'バイト列> バイト列の読み手<'バイト列> {
    pub(super) const fn fromバイト列(バイト列: &'バイト列 [u8]) -> Self {
        Self { バイト列 }
    }

    /// @contract 位置から長さのバイト数を借りる。範囲がファイルに収まらなければエラーを返す。
    pub(super) fn try_範囲を借りる(&self, 何を: &'static str, 位置: ファイル上の位置, 長さ: u64) -> Result<&'バイト列 [u8], PEの表のparseError> {
        self.範囲を借りる(位置, 長さ).ok_or_else(|| self.範囲の外(何を, 位置, 長さ))
    }

    pub(super) fn try_parse16ビットの値(&self, 何を: &'static str, 位置: ファイル上の位置) -> Result<u16, PEの表のparseError> {
        let &[下位, 上位] = self.try_範囲を借りる(何を, 位置, 2)? else {
            return Err(self.範囲の外(何を, 位置, 2));
        };
        Ok(u16::from_le_bytes([下位, 上位]))
    }

    pub(super) fn try_parse32ビットの値(&self, 何を: &'static str, 位置: ファイル上の位置) -> Result<u32, PEの表のparseError> {
        let &[第1, 第2, 第3, 第4] = self.try_範囲を借りる(何を, 位置, 4)? else {
            return Err(self.範囲の外(何を, 位置, 4));
        };
        Ok(u32::from_le_bytes([第1, 第2, 第3, 第4]))
    }

    /// @explain 位置にある32ビットの値を、相対仮想アドレスとして読む。
    pub(super) fn try_parse相対仮想アドレス(&self, 何を: &'static str, 位置: ファイル上の位置) -> Result<相対仮想アドレス, PEの表のparseError> {
        Ok(相対仮想アドレス::from32ビットの値(self.try_parse32ビットの値(何を, 位置)?))
    }

    /// @explain 位置にある32ビットの値を、ファイル上の位置として読む。
    pub(super) fn try_parseファイル上の位置(&self, 何を: &'static str, 位置: ファイル上の位置) -> Result<ファイル上の位置, PEの表のparseError> {
        Ok(ファイル上の位置::from先頭からの距離(u64::from(self.try_parse32ビットの値(何を, 位置)?)))
    }

    /// @purpose 位置から長さのバイトが全部零か。終わりを示す零の項目を見分けるのに使う。
    pub(super) fn try_全部が零か(&self, 何を: &'static str, 位置: ファイル上の位置, 長さ: u64) -> Result<bool, PEの表のparseError> {
        Ok(self.try_範囲を借りる(何を, 位置, 長さ)?.iter().all(|バイト| *バイト == 0))
    }

    /// @explain @contract 位置から、零で終わるASCIIの名前を読む。零がファイルの終わりまでに無い名前と、ASCIIでない名前はエラーを返す。
    pub(super) fn try_parse零で終わる名前(&self, 何を: &'static str, 位置: ファイル上の位置) -> Result<DLLの名前, PEの表のparseError> {
        let 残り = usize::try_from(位置.先頭からの距離()).ok().and_then(|開始| self.バイト列.get(開始..)).ok_or_else(|| self.範囲の外(何を, 位置, 1))?;
        let 長さ = 残り.iter().position(|バイト| *バイト == 0).ok_or(PEの表のparseError::名前が終わらない { 何を, 位置 })?;
        let 名前のエラー = || PEの表のparseError::名前がASCIIでない { 何を, 位置 };
        let 文字列 = std::str::from_utf8(&残り[..長さ]).map_err(|_| 名前のエラー())?;
        DLLの名前::try_from_asciiの文字列(文字列.to_string()).map_err(|_| 名前のエラー())
    }

    fn 範囲を借りる(&self, 位置: ファイル上の位置, 長さ: u64) -> Option<&'バイト列 [u8]> {
        let 開始 = 位置.先頭からの距離();
        let 終わり = 開始.checked_add(長さ)?;
        self.バイト列.get(usize::try_from(開始).ok()?..usize::try_from(終わり).ok()?)
    }

    fn 範囲の外(&self, 何を: &'static str, 位置: ファイル上の位置, 長さ: u64) -> PEの表のparseError {
        PEの表のparseError::範囲の外 {
            何を,
            位置,
            長さ,
            ファイルの大きさ: self.バイト列.len(),
        }
    }
}
