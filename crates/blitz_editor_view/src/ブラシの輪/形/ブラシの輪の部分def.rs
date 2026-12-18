//! @coupled @contract @explain ブラシの輪の部分: ブラシの範囲の輪の三角形が、円環と塗り円のどちらの部分か、と、その部分の色。
//! 工程: 形。三角形が円環か塗り円かの区別である。部分ごとの色の定数(見た目の値)も、このファイルが持つ。
//! 色は、チャンク編集のブラシの範囲の輪(ブラウザ版のブラシの輪)と同じシアンである。層4は描画(`blitz_render`)を知らないため、色は成分の値で返し、重ね描きの色へ変えるのは道具の画面が行う。

use blitz_design::{MValueObject, M不変Data};

/// @external @explain 円環の色。sRGBで符号化した赤・緑・青と不透明度であり、シアン(#06b6d4)の不透明度0.85である。
const 円環の色: [u8; 4] = [0x06, 0xb6, 0xd4, 217];
/// @external @explain 塗り円の色。sRGBで符号化した赤・緑・青と不透明度であり、円環と同じシアンの不透明度0.15である。
const 塗り円の色: [u8; 4] = [0x06, 0xb6, 0xd4, 38];

/// @explain ブラシの輪の部分とは、ブラシの範囲の輪の三角形が、半径の縁に沿う細い円環のメッシュか、内側の塗り円の扇かの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ブラシの輪の部分 {
    /// @explain 半径の0.9倍から1倍までの円環のメッシュ。
    円環,
    /// @explain 半径の0.9倍までの塗り円の扇。
    塗り円,
}

impl M不変Data for ブラシの輪の部分 {}
impl MValueObject for ブラシの輪の部分 {}

impl ブラシの輪の部分 {
    /// @external @explain この部分の色。sRGBで符号化した赤・緑・青と不透明度の順の成分である。
    pub fn 色の成分(self) -> [u8; 4] {
        match self {
            Self::円環 => 円環の色,
            Self::塗り円 => 塗り円の色,
        }
    }
}
