//! 簡単な描き方の背景の色のパスが画素段へ渡す16バイトの即時定数。`shaders/simple_background.slang`の`BackgroundPush`の並びの正本である。
//! 並びは、sRGBで符号化した赤・緑・青を0から1へ写した32ビット実数3つと、使わない32ビット実数1つである。
//! 線形へ戻すのはシェーダーであり、CPUは符号化した値を割り算で0から1へ写すだけにする。表示の側の色の正本(`背景の色`)がsRGBの値を持つためである。

use crate::フレーム描画入力def::背景の色;

/// 即時定数のバイト長。パイプラインレイアウトの範囲と、積むときのバイト列の長さがこの値を読む。
pub(crate) const 即時定数のバイト長: usize = 16;

/// sRGBで符号化した成分の最大値。成分をこの値で割って0から1へ写す。
const 成分の最大値: f32 = 255.0;

/// 背景の色のパスが積む即時定数の値。
#[derive(Clone, Copy)]
pub(crate) struct 背景の色の即時定数 {
    背景の色: 背景の色,
}

impl 背景の色の即時定数 {
    pub(crate) const fn from背景の色(背景の色: 背景の色) -> Self {
        Self { 背景の色 }
    }

    /// GPU境界: `BackgroundPush`の並びのリトルエンディアンのバイト列。
    pub(crate) fn toバイト列(self) -> [u8; 即時定数のバイト長] {
        let mut バイト列 = [0u8; 即時定数のバイト長];
        for (区画, 成分) in バイト列[..12].chunks_exact_mut(4).zip(self.背景の色.赤緑青()) {
            区画.copy_from_slice(&(f32::from(成分) / 成分の最大値).to_le_bytes());
        }
        バイト列
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 赤緑青を0から1へ写して並びの位置に置き4つ目を0にする() {
        let バイト列 = 背景の色の即時定数::from背景の色(背景の色::from赤緑青([255, 0, 51])).toバイト列();
        let 成分 = |位置: usize| f32::from_le_bytes([バイト列[位置], バイト列[位置 + 1], バイト列[位置 + 2], バイト列[位置 + 3]]);
        assert_eq!(成分(0), 1.0);
        assert_eq!(成分(4), 0.0);
        assert_eq!(成分(8), 0.2);
        assert_eq!(&バイト列[12..], &[0, 0, 0, 0]);
    }
}
