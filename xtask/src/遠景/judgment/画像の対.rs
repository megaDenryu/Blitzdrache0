//! RGBA8とD32の対を同じ寸法の検収画像として読む。
//!
//! 読む段の破れと2枚の寸法の食い違いを別の型で返すのは、前者が採り直しで直る器の破れであり、
//! 後者が突き合わせの前提そのものへ課した判定であるためである。
//! 寸法の行を数の対として読む工程は`size_file`が持つ。

#[path = "画像の対/寸法のファイル.rs"]
mod 寸法のファイル;

use blitz_file::名前の生成Error;

use super::判定の名前の組み立て::突き合わせる二枚の絵の寸法;
use crate::acceptance::{判定Error, 画像の幅};
use crate::verify::遠景の検収のパス;
use crate::遠景::error::採取の読み取りError;

pub(super) struct 検収画像 {
    pub(super) 幅: usize,
    pub(super) 高さ: usize,
    pub(super) 色: Vec<u8>,
    pub(super) 深度: Vec<f32>,
}

impl 検収画像 {
    pub(super) fn try_読む(置き場: &遠景の検収のパス, 名前: &str) -> Result<Self, 採取の読み取りError> {
        let 名前の破れ = |理由: 名前の生成Error| 採取の読み取りError::名前をファイル名にできない { 名前: 名前.to_string(), 理由 };
        let 鍵 = 名前.to_string();
        let 寸法のパス = 置き場.提示色の寸法(&鍵).map_err(名前の破れ)?;
        let (幅, 高さ) = 寸法のファイル::try_幅と高さを読む(&寸法のパス)?;
        let 色 = 寸法のファイル::try_バイト列を読む(&置き場.提示色の画素(&鍵).map_err(名前の破れ)?)?;
        let 深度バイト = 寸法のファイル::try_バイト列を読む(&置き場.最終深度(&鍵).map_err(名前の破れ)?)?;
        let 画素数 = 幅.checked_mul(高さ).ok_or(採取の読み取りError::画素数が桁あふれした { パス: 寸法のパス, 幅, 高さ })?;
        if 色.len() != 画素数 * 4 || 深度バイト.len() != 画素数 * 4 {
            return Err(採取の読み取りError::寸法とバイト長が食い違う {
                名前: 名前.to_string(),
                画素数,
                色のバイト長: 色.len(),
                深度のバイト長: 深度バイト.len(),
            });
        }
        let 深度 = 深度バイト.chunks_exact(4).map(|値| f32::from_le_bytes([値[0], 値[1], 値[2], 値[3]])).collect();
        Ok(Self { 幅, 高さ, 色, 深度 })
    }

    pub(super) fn try_同じ寸法を課す(&self, 相手: &Self) -> Result<(), 判定Error> {
        突き合わせる二枚の絵の寸法.try_文字列の一致を課す(&相手.寸法の文字列(), &self.寸法の文字列())
    }

    pub(super) fn 画素数(&self) -> usize {
        self.幅 * self.高さ
    }
    pub(super) fn 画像の幅(&self) -> 画像の幅 {
        画像の幅::new(self.幅)
    }
    pub(super) fn 色画素(&self, 添字: usize) -> &[u8] {
        &self.色[添字 * 4..添字 * 4 + 4]
    }
    pub(super) fn 深度画素(&self, 添字: usize) -> [u8; 4] {
        self.深度[添字].to_le_bytes()
    }
    pub(super) fn 非有限深度数(&self) -> usize {
        self.深度.iter().filter(|値| !値.is_finite()).count()
    }

    fn 寸法の文字列(&self) -> String {
        format!("幅{}・高さ{}", self.幅, self.高さ)
    }
}
