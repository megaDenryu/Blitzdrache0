//! @explain @contract @see 実行時アセットの内容(共通ヘッダーの後ろ)を、境界の外へ進まずに先頭から読み進める位置。どんなバイト列でも panic しない。名簿と台本の内容の読み手が持ち、値の読み方の土台を共有する。
//! 参照: `_doc/設計/アセット実行時形式.md`

use blitz_engine::バイト列の読み書きError;

/// @explain @contract 内容の読み手とは、実行時アセットの内容のバイト列のうち、まだ読んでいない残りのことである。件数・文字列・整数・有無の読み方だけを持ち、何のアセットの並べ方かは知らない。
pub(crate) struct 内容の読み手<'内容> {
    残り: &'内容 [u8],
}

impl<'内容> 内容の読み手<'内容> {
    pub(crate) fn new(内容: &'内容 [u8]) -> Self {
        Self { 残り: 内容 }
    }

    // @explain @contract 件数を読み、1件あたりの最小バイト数をかけた量が残りを超えるなら、確保の前に断る。
    pub(crate) fn try_read件数(&mut self, 一件の最小バイト数: usize) -> Result<usize, バイト列の読み書きError> {
        let 宣言件数 = usize::try_from(self.try_read_u32()?).map_err(|_| バイト列の読み書きError::長さ表現不能)?;
        let 必要なバイト数 = 宣言件数.checked_mul(一件の最小バイト数).ok_or(バイト列の読み書きError::長さ表現不能)?;
        if 必要なバイト数 > self.残り.len() {
            return Err(バイト列の読み書きError::件数過大 {
                宣言件数, 残りバイト数: self.残り.len()
            });
        }
        Ok(宣言件数)
    }

    pub(crate) fn try_read文字列(&mut self) -> Result<&'内容 str, バイト列の読み書きError> {
        let 長さ = self.try_read件数(1)?;
        let (文字列のバイト列, 残り) = self.残り.split_at_checked(長さ).ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        std::str::from_utf8(文字列のバイト列).map_err(|_| バイト列の読み書きError::不正な文字列)
    }

    pub(crate) fn try_read_i32(&mut self) -> Result<i32, バイト列の読み書きError> {
        Ok(i32::from_le_bytes(self.try_read4バイト()?))
    }

    pub(crate) fn try_read_f32(&mut self) -> Result<f32, バイト列の読み書きError> {
        Ok(f32::from_le_bytes(self.try_read4バイト()?))
    }

    pub(crate) fn try_read_u32(&mut self) -> Result<u32, バイト列の読み書きError> {
        Ok(u32::from_le_bytes(self.try_read4バイト()?))
    }

    pub(crate) fn try_read_u64(&mut self) -> Result<u64, バイト列の読み書きError> {
        let (先頭, 残り) = self.残り.split_first_chunk::<8>().ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        Ok(u64::from_le_bytes(*先頭))
    }

    // @explain @contract 有無を1バイトから読む。0と1以外は断る。
    pub(crate) fn try_read有無(&mut self) -> Result<bool, バイト列の読み書きError> {
        let (先頭, 残り) = self.残り.split_first().ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        match *先頭 {
            0 => Ok(false),
            1 => Ok(true),
            不正な値 => Err(バイト列の読み書きError::不正な有無判別値(不正な値)),
        }
    }

    // @contract 読み残しのバイトがあれば断る。
    pub(crate) fn check末尾まで読んだこと(&self) -> Result<(), バイト列の読み書きError> {
        if self.残り.is_empty() {
            return Ok(());
        }
        Err(バイト列の読み書きError::未読末尾(self.残り.len()))
    }

    fn try_read4バイト(&mut self) -> Result<[u8; 4], バイト列の読み書きError> {
        let (先頭, 残り) = self.残り.split_first_chunk::<4>().ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        Ok(*先頭)
    }
}
