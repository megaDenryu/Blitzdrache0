//! @explain @contract RIFFの塊の読み手: RIFF の本体を先頭から読み、塊を1つずつ返す。長さが奇数の塊の末尾に付く詰め物の1バイトは読み飛ばす。
//! 宣言された長さが残りのバイト数より大きい塊は、途中で切れたファイルとしてエラーを返し、そこで読み取りを終える。

use super::riffの塊def::RIFFの塊;
use super::リトルエンディアンのバイト列def::リトルエンディアンのバイト列;
use crate::WAVを読めないError;

const 見出しの長さ: usize = 8;

/// @explain RIFFの塊の読み手とは、RIFF の本体のうち、まだ読んでいない残りのバイト列を持ち、先頭から塊を1つずつ取り出すもののことである。
#[derive(Debug)]
pub(super) struct RIFFの塊の読み手<'a> {
    残り: &'a [u8],
}

impl<'a> RIFFの塊の読み手<'a> {
    /// @explain RIFF の本体(形式の種類 `WAVE` の後ろ)を読む読み手を作る。
    pub(super) fn new(本体: &'a [u8]) -> Self {
        Self { 残り: 本体 }
    }

    // @explain エラーを返した後は何も返さないよう、残りを空にする。
    fn 読み取りを終えてエラーにする(&mut self, 塊の名前: String, 宣言したバイト数: usize, 残りのバイト数: usize) -> WAVを読めないError {
        self.残り = &[];
        WAVを読めないError::塊が途中で切れている {
            塊の名前, 宣言したバイト数, 残りのバイト数
        }
    }
}

impl<'a> Iterator for RIFFの塊の読み手<'a> {
    type Item = Result<RIFFの塊<'a>, WAVを読めないError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.残り.is_empty() {
            return None;
        }
        let 残り = リトルエンディアンのバイト列::new(self.残り);
        let (Some(名前), Some(宣言した長さ)) = (残り.塊の名前(0), 残り.u32の値(4)) else {
            let 残りのバイト数 = self.残り.len();
            return Some(Err(self.読み取りを終えてエラーにする("塊の見出し".to_owned(), 見出しの長さ, 残りのバイト数)));
        };
        let 長さ = usize::try_from(宣言した長さ).unwrap_or(usize::MAX);
        let Some(中身) = 残り.部分バイト列(見出しの長さ, 長さ) else {
            let 残りのバイト数 = self.残り.len().saturating_sub(見出しの長さ);
            return Some(Err(self.読み取りを終えてエラーにする(String::from_utf8_lossy(&名前).into_owned(), 長さ, 残りのバイト数)));
        };
        let 詰め物 = 長さ % 2;
        self.残り = self.残り.get(見出しの長さ + 長さ + 詰め物..).unwrap_or(&[]);
        Some(Ok(RIFFの塊::new(名前, 中身)))
    }
}
