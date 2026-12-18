//! @explain @coupled @purpose @contract @external 簡単な描き方の背景の色のパスが画素段へ渡す16バイトの即時定数。`shaders/simple_background.slang`の`BackgroundPush`の列の正本である。
//! 列は、sRGBで符号化した赤・緑・青を0から1へ写した32ビット実数3つと、使わない32ビット実数1つである。
//! 線形へ戻すのはシェーダーであり、CPUは符号化した値を割り算で0から1へ写すだけにする。表示の側の色の正本(`背景の色`)がsRGBの値を持つためである。

use crate::フレーム描画入力def::背景の色;

/// @explain 列の1成分(32ビット実数)のバイト長。
const 成分のバイト長: usize = 4;

/// @explain 列のうち、赤・緑・青の3成分が占めるバイト長。残りの1成分は使わない。
const 赤緑青のバイト長: usize = 成分のバイト長 * 3;

/// @explain @contract 即時定数のバイト長。赤・緑・青と使わない1つの4成分である。パイプラインレイアウトの範囲と、積むときのバイト列の長さがこの値を読む。
const 即時定数のバイト長: usize = 成分のバイト長 * 4;

/// @explain @external sRGBで符号化した成分の最大値。成分をこの値で割って0から1へ写す。
const 成分の最大値: f32 = 255.0;

#[derive(Clone, Copy)]
pub(crate) struct 背景の色の即時定数 {
    背景の色: 背景の色,
}

impl 背景の色の即時定数 {
    pub(crate) const fn from背景の色(背景の色: 背景の色) -> Self {
        Self { 背景の色 }
    }

    /// @explain @coupled GPU境界: `BackgroundPush`の列のリトルエンディアンのバイト列。
    pub(crate) fn toバイト列(self) -> [u8; 即時定数のバイト長] {
        let mut バイト列 = [0u8; 即時定数のバイト長];
        for (区画, 成分) in バイト列[..赤緑青のバイト長].chunks_exact_mut(成分のバイト長).zip(self.背景の色.赤緑青()) {
            区画.copy_from_slice(&(f32::from(成分) / 成分の最大値).to_le_bytes());
        }
        バイト列
    }

    /// @explain パイプラインレイアウトの即時定数の範囲へ渡す、u32のバイト長。
    pub(crate) fn バイト長のu32() -> u32 {
        u32::try_from(即時定数のバイト長).unwrap_or_else(|_| panic!("背景の色の即時定数のバイト長{即時定数のバイト長}がu32に収まらない"))
    }
}
