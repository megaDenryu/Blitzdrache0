//! @explain 候補の本体や前の保存単位の塊を、指定した範囲の先頭から順に読む。ファイルからは範囲内に限って先読みし、メモリからは必要なバイト列を直接読む。

use super::バイト数をu64へ変換する;
use super::ファイル内の範囲def::ファイル内の範囲;
use super::保存単位のread_error::保存単位のreadError;
use super::容れ物の読み込み元def::{try_範囲の長さのバイト列を確保する, 容れ物の読み込み元};

pub(super) struct 範囲の読み手<'読み込み元, 読み込み元の型: 容れ物の読み込み元> {
    読み込み元: &'読み込み元 mut 読み込み元の型,
    範囲: ファイル内の範囲,
    次の位置: u64,
    バッファ: &'読み込み元 mut Vec<u8>,
    バッファ内の位置: usize, // 次に使うバイトの添字。末尾に達したら次の範囲を読む
    バッファの最大バイト数: usize,
}

impl<'読み込み元, 読み込み元の型: 容れ物の読み込み元> 範囲の読み手<'読み込み元, 読み込み元の型> {
    pub(super) fn from読み込み元と範囲とバッファ(
        読み込み元: &'読み込み元 mut 読み込み元の型, 範囲: ファイル内の範囲, バッファ: &'読み込み元 mut Vec<u8>, バッファの最大バイト数: usize
    ) -> Self {
        バッファ.clear();
        Self {
            読み込み元,
            範囲,
            次の位置: 範囲.先頭(),
            バッファ,
            バッファ内の位置: 0,
            バッファの最大バイト数: if 読み込み元の型::バッファを使うか { バッファの最大バイト数 } else { 0 },
        }
    }

    pub(super) fn 次の位置(&self) -> u64 {
        self.次の位置
    }

    pub(super) fn try_readバイト列(&mut self, 長さ: u64) -> Result<Vec<u8>, 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 範囲 = self.範囲.部分範囲を切り出す(self.次の位置, 長さ).ok_or(保存単位のreadError::内容破損)?;
        let mut バイト列 = try_範囲の長さのバイト列を確保する(範囲)?;
        self.try_read続きのバイト列(&mut バイト列)?;
        Ok(バイト列)
    }

    pub(super) fn try_read続きのバイト列(&mut self, 書き込み先: &mut [u8]) -> Result<(), 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 終わり = self.範囲.calc範囲内の終了位置(self.次の位置, バイト数をu64へ変換する(書き込み先.len())).ok_or(保存単位のreadError::内容破損)?;
        let mut 残り = 書き込み先;
        while !残り.is_empty() {
            let 未読のバイト列 = &self.バッファ[self.バッファ内の位置..];
            if 未読のバイト列.is_empty() {
                if 残り.len() >= self.バッファの最大バイト数 {
                    self.読み込み元.try_read指定位置のバイト列(self.次の位置, 残り)?;
                    self.次の位置 = 終わり;
                    return Ok(());
                }
                self.try_read次の範囲をバッファへ()?;
                continue;
            }
            let バイト数 = 残り.len().min(未読のバイト列.len());
            let (先頭, 後ろ) = 残り.split_at_mut(バイト数);
            先頭.copy_from_slice(&未読のバイト列[..バイト数]);
            self.バッファ内の位置 += バイト数;
            self.次の位置 += バイト数をu64へ変換する(バイト数);
            残り = 後ろ;
        }
        Ok(())
    }

    pub(super) fn try_read指定した長さを飛ばす(&mut self, 長さ: u64) -> Result<(), 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 終わり = self.範囲.calc範囲内の終了位置(self.次の位置, 長さ).ok_or(保存単位のreadError::内容破損)?;
        if self.バッファの最大バイト数 == 0 {
            self.次の位置 = 終わり;
            return Ok(());
        }
        while self.次の位置 < 終わり {
            if self.バッファ内の位置 == self.バッファ.len() {
                self.try_read次の範囲をバッファへ()?;
            }
            let 残り = usize::try_from(終わり - self.次の位置).unwrap_or(usize::MAX);
            let バイト数 = 残り.min(self.バッファ.len() - self.バッファ内の位置);
            self.バッファ内の位置 += バイト数;
            self.次の位置 += バイト数をu64へ変換する(バイト数);
        }
        Ok(())
    }

    fn try_read次の範囲をバッファへ(&mut self) -> Result<(), 保存単位のreadError<読み込み元の型::入出力Error>> {
        let 残り = usize::try_from(self.範囲.終わり() - self.次の位置).unwrap_or(usize::MAX);
        let バイト数 = 残り.min(self.バッファの最大バイト数);
        if self.バッファ.capacity() < バイト数 {
            *self.バッファ = Vec::new();
            self.バッファ.try_reserve_exact(バイト数)?;
        }
        self.バッファ.resize(バイト数, 0);
        self.読み込み元.try_read指定位置のバイト列(self.次の位置, self.バッファ.as_mut_slice())?;
        self.バッファ内の位置 = 0;
        Ok(())
    }
}
