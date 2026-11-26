//! 候補の本体や前の件の塊を、指定した範囲の先頭から順に読む。ファイルからは範囲内に限って先読みし、メモリからは必要なバイトを直接読む。

use super::バイト数をu64へ変換する;
use super::ファイル内の範囲def::ファイル内の範囲;
use super::容れ物の読み元def::{件の読み込みの中断, 容れ物の読み元, try_範囲に合う配列};

pub(super) struct 範囲の読み手<'読み元, 読み元の型: 容れ物の読み元> {
    読み元: &'読み元 mut 読み元の型,
    範囲: ファイル内の範囲,
    次の位置: u64,
    バッファ: Vec<u8>,
    バッファ内の位置: usize, // 次に使うバイトの添字。末尾に達したら次の範囲を読む
    バッファの最大バイト数: usize,
}

impl<'読み元, 読み元の型: 容れ物の読み元> 範囲の読み手<'読み元, 読み元の型> {
    pub(super) fn new(読み元: &'読み元 mut 読み元の型, 範囲: ファイル内の範囲, バッファの最大バイト数: usize) -> Self {
        Self {
            読み元,
            範囲,
            次の位置: 範囲.先頭(),
            バッファ: Vec::new(),
            バッファ内の位置: 0,
            バッファの最大バイト数: if 読み元の型::バッファを使う { バッファの最大バイト数 } else { 0 },
        }
    }

    pub(super) fn 範囲を替える(&mut self, 範囲: ファイル内の範囲) {
        self.範囲 = 範囲;
        self.次の位置 = 範囲.先頭();
        self.バッファ.clear();
        self.バッファ内の位置 = 0;
    }

    pub(super) fn 次の位置(&self) -> u64 {
        self.次の位置
    }

    pub(super) fn try_readバイト列(&mut self, 長さ: u64) -> Result<Vec<u8>, 件の読み込みの中断<読み元の型::入出力Error>> {
        let 範囲 = self.範囲.try_部分範囲(self.次の位置, 長さ).ok_or(件の読み込みの中断::内容不備)?;
        let mut バイト列 = try_範囲に合う配列(範囲)?;
        self.try_read続き(&mut バイト列)?;
        Ok(バイト列)
    }

    pub(super) fn try_read続き(&mut self, 書き込み先: &mut [u8]) -> Result<(), 件の読み込みの中断<読み元の型::入出力Error>> {
        let 終わり = self.範囲.try_calc範囲内の終わり(self.次の位置, バイト数をu64へ変換する(書き込み先.len())).ok_or(件の読み込みの中断::内容不備)?;
        let mut 残り = 書き込み先;
        while !残り.is_empty() {
            let 未読のバイト列 = &self.バッファ[self.バッファ内の位置..];
            if 未読のバイト列.is_empty() {
                if 残り.len() >= self.バッファの最大バイト数 {
                    self.読み元.try_read指定位置から(self.次の位置, 残り)?;
                    self.次の位置 = 終わり;
                    return Ok(());
                }
                self.try_readバッファ()?;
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

    pub(super) fn try_読み捨てる(&mut self, 長さ: u64) -> Result<(), 件の読み込みの中断<読み元の型::入出力Error>> {
        let 終わり = self.範囲.try_calc範囲内の終わり(self.次の位置, 長さ).ok_or(件の読み込みの中断::内容不備)?;
        if self.バッファの最大バイト数 == 0 {
            self.次の位置 = 終わり;
            return Ok(());
        }
        while self.次の位置 < 終わり {
            if self.バッファ内の位置 == self.バッファ.len() {
                self.try_readバッファ()?;
            }
            let 残り = usize::try_from(終わり - self.次の位置).unwrap_or(usize::MAX);
            let バイト数 = 残り.min(self.バッファ.len() - self.バッファ内の位置);
            self.バッファ内の位置 += バイト数;
            self.次の位置 += バイト数をu64へ変換する(バイト数);
        }
        Ok(())
    }

    fn try_readバッファ(&mut self) -> Result<(), 件の読み込みの中断<読み元の型::入出力Error>> {
        let 残り = usize::try_from(self.範囲.終わり() - self.次の位置).unwrap_or(usize::MAX);
        let バイト数 = 残り.min(self.バッファの最大バイト数);
        if self.バッファ.capacity() < バイト数 {
            self.バッファ = Vec::new();
            self.バッファ.try_reserve_exact(バイト数).map_err(|_| 件の読み込みの中断::内容不備)?;
        }
        self.バッファ.resize(バイト数, 0);
        self.読み元.try_read指定位置から(self.次の位置, &mut self.バッファ)?;
        self.バッファ内の位置 = 0;
        Ok(())
    }
}
