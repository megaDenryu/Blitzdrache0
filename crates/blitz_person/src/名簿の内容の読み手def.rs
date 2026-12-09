//! 名簿の内容(共通ヘッダーの後ろ)を、境界の外へ進まずに先頭から読み進める位置。どんなバイト列でも panic しない。
//! 参照: `_doc/設計/アセット実行時形式.md`「人物の名簿内容の版1」

use blitz_engine::{チャンク座標, バイト列の読み書きError};
use blitz_math::メートル;

use crate::{チャンクの北西の角から測った単精度の位置, 人物の名前, 人物の識別子, 人物を置いた位置, 置いた人物, 置いた人物の名簿のreadError};

/// 名簿の内容の読み手とは、名簿の内容のバイト列のうち、まだ読んでいない残りのことである。
pub(crate) struct 名簿の内容の読み手<'内容> {
    残り: &'内容 [u8],
}

impl<'内容> 名簿の内容の読み手<'内容> {
    // 人物1人が最も短いときのバイト数。書き手の `try_write人物` の並びを数えた量である。識別子と名前が1バイトずつ(長さ4バイトを含め各5バイト)と、チャンクの番号2つと長さ2つ(各4バイト)である。
    pub(crate) const 人物1人の最小バイト数: usize = 26;

    pub(crate) fn new(内容: &'内容 [u8]) -> Self {
        Self { 残り: 内容 }
    }

    // 件数を読み、1件あたりの最小バイト数をかけた量が残りを超えるなら、確保の前に断る。
    pub(crate) fn try_read件数(&mut self, 一件の最小バイト数: usize) -> Result<usize, バイト列の読み書きError> {
        let 宣言件数 = usize::try_from(self.try_readu32()?).map_err(|_| バイト列の読み書きError::長さ表現不能)?;
        let 必要なバイト数 = 宣言件数.checked_mul(一件の最小バイト数).ok_or(バイト列の読み書きError::長さ表現不能)?;
        if 必要なバイト数 > self.残り.len() {
            return Err(バイト列の読み書きError::件数過大 {
                宣言件数, 残りバイト数: self.残り.len()
            });
        }
        Ok(宣言件数)
    }

    // 人物1人を、書き手が書いた順に読む。
    pub(crate) fn try_read人物(&mut self) -> Result<置いた人物, 置いた人物の名簿のreadError> {
        let 識別子 = 人物の識別子::try_new(self.try_read文字列()?.to_owned())?;
        let 名前 = 人物の名前::try_new(self.try_read文字列()?.to_owned())?;
        let チャンク = チャンク座標::new(self.try_readチャンクの番号()?, self.try_readチャンクの番号()?);
        let チャンクの中の位置 = チャンクの北西の角から測った単精度の位置::try_from東と南へ測った長さ(self.try_read長さ()?, self.try_read長さ()?)?;
        Ok(置いた人物::new(識別子, 名前, 人物を置いた位置::new(チャンク, チャンクの中の位置)))
    }

    pub(crate) fn try_read文字列(&mut self) -> Result<&'内容 str, バイト列の読み書きError> {
        let 長さ = self.try_read件数(1)?;
        let (文字列のバイト列, 残り) = self.残り.split_at_checked(長さ).ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        std::str::from_utf8(文字列のバイト列).map_err(|_| バイト列の読み書きError::不正な文字列)
    }

    pub(crate) fn try_readチャンクの番号(&mut self) -> Result<i32, バイト列の読み書きError> {
        Ok(i32::from_le_bytes(self.try_read4バイト()?))
    }

    pub(crate) fn try_read長さ(&mut self) -> Result<メートル, 置いた人物の名簿のreadError> {
        Ok(メートル::try_new(self.try_read単精度の小数()?)?)
    }

    pub(crate) fn try_read単精度の小数(&mut self) -> Result<f32, バイト列の読み書きError> {
        Ok(f32::from_le_bytes(self.try_read4バイト()?))
    }

    // 読み残しのバイトがあれば断る。
    pub(crate) fn check末尾まで読んだこと(&self) -> Result<(), バイト列の読み書きError> {
        if self.残り.is_empty() {
            return Ok(());
        }
        Err(バイト列の読み書きError::未読末尾(self.残り.len()))
    }

    pub(crate) fn try_readu32(&mut self) -> Result<u32, バイト列の読み書きError> {
        Ok(u32::from_le_bytes(self.try_read4バイト()?))
    }

    pub(crate) fn try_readu64(&mut self) -> Result<u64, バイト列の読み書きError> {
        let (先頭, 残り) = self.残り.split_first_chunk::<8>().ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        Ok(u64::from_le_bytes(*先頭))
    }

    // 有無を1バイトから読む。0と1以外は断る。
    pub(crate) fn try_read有無(&mut self) -> Result<bool, バイト列の読み書きError> {
        let (先頭, 残り) = self.残り.split_first().ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        match *先頭 {
            0 => Ok(false),
            1 => Ok(true),
            不正な値 => Err(バイト列の読み書きError::不正な有無判別値(不正な値)),
        }
    }

    fn try_read4バイト(&mut self) -> Result<[u8; 4], バイト列の読み書きError> {
        let (先頭, 残り) = self.残り.split_first_chunk::<4>().ok_or(バイト列の読み書きError::内容終端)?;
        self.残り = 残り;
        Ok(*先頭)
    }
}
