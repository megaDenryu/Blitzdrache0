//! @explain @see 開発用UIテクスチャ用のCPU側データ(RGBA8、縮小段不要)と、一部を書き換えるときの書き込み位置。
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断33」。

use thiserror::Error;

/// @explain `UIテクスチャ素材::try_new` が失敗したときのエラー。
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum UIテクスチャ素材の生成Error {
    #[error("UIテクスチャのrgba8バイト長が幅*高さ*4と一致しない: 期待{期待バイト数}, 実際{実バイト数}")]
    バイト長不一致 { 期待バイト数: usize, 実バイト数: usize }, // rgba8のバイト長が幅*高さ*4と一致しなかった
}

/// @explain GPUへ登録するUIテクスチャ1枚ぶんのCPU側データ。縮小段は生成しない。
#[derive(Debug, Clone, PartialEq)]
pub struct UIテクスチャ素材 {
    幅: u32,
    高さ: u32,
    rgba8: Vec<u8>,
}

impl UIテクスチャ素材 {
    /// @explain @contract `rgba8.len() == 幅 * 高さ * 4`であることを検証して生成する。
    pub fn try_new(幅: u32, 高さ: u32, rgba8: Vec<u8>) -> Result<Self, UIテクスチャ素材の生成Error> {
        let 期待バイト数の64ビット中間値 = u64::from(幅) * u64::from(高さ) * 4;
        let 期待バイト数 = usize::try_from(期待バイト数の64ビット中間値).unwrap_or_else(|_| panic!("UIテクスチャの期待バイト数がusizeに収まらない: {期待バイト数の64ビット中間値}"));
        if rgba8.len() != 期待バイト数 {
            return Err(UIテクスチャ素材の生成Error::バイト長不一致 {
                期待バイト数, 実バイト数: rgba8.len()
            });
        }
        Ok(Self { 幅, 高さ, rgba8 })
    }

    pub(crate) fn 幅(&self) -> u32 {
        self.幅
    }

    pub(crate) fn 高さ(&self) -> u32 {
        self.高さ
    }

    pub(crate) fn rgba8(&self) -> &[u8] {
        &self.rgba8
    }
}

/// @explain @purpose UIテクスチャの一部を書き換えるときに、書き込む領域の左上の角を、テクスチャの左上の角から右と下へ数えた画素で指す位置。
/// 横と縦を裸の`u32`の組で受けないのは、素材の幅と高さと同じ型が隣に並び、位置と寸法を取り違えても署名が通るためである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UIテクスチャの書き込み位置 {
    横: u32,
    縦: u32,
}

impl UIテクスチャの書き込み位置 {
    /// @explain @coupled 横と縦の画素の位置から作る。テクスチャに収まるかは書き換えを受け取るレンダラーが確認する。
    pub fn new(横: u32, 縦: u32) -> Self {
        Self { 横, 縦 }
    }

    /// @explain テクスチャの左上の角から右へ数えた画素の数。
    pub fn 横(&self) -> u32 {
        self.横
    }

    /// @explain テクスチャの左上の角から下へ数えた画素の数。
    pub fn 縦(&self) -> u32 {
        self.縦
    }
}
