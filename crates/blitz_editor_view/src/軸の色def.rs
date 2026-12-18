//! @external @see 軸の色: x・y・z の軸を描くときの色(見た目の値)。ギズモの線・床の格子の軸の線・左下の軸の三脚の3つが、この1か所から読む。
//! 値は「配置情報の約束」の「ギズモ」の2が決める(x は赤 `#ef4444`、y は緑 `#22c55e`、z は青 `#3b82f6`)。egui の色(`重ねる色` を図形にする工程)と重ね描きの色(層6が床の格子の軸の線を重ね描きの頂点へ写す工程)の両方を、この値から作る。層4は描画(`blitz_render`)を知らないため、sRGB で符号化した成分の値で返す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の2。`_doc/設計/画面に描く物の作り.md` の4節「見た目の値は1か所に置く」。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

/// @explain 軸の色とは、x・y・z の軸のどれかを描く色の、sRGB で符号化した赤・緑・青の成分のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 軸の色 {
    成分: [u8; 3],
}

impl M不変Data for 軸の色 {}
impl MValueObject for 軸の色 {}

impl 軸の色 {
    /// @explain 軸の色。x は赤、y は緑、z は青である。
    pub fn from座標軸(軸: 座標軸) -> Self {
        let 成分 = match 軸 {
            座標軸::X => [0xef, 0x44, 0x44],
            座標軸::Y => [0x22, 0xc5, 0x5e],
            座標軸::Z => [0x3b, 0x82, 0xf6],
        };
        Self { 成分 }
    }

    /// @explain sRGB で符号化した赤・緑・青の成分。
    pub fn 赤緑青の成分(self) -> [u8; 3] {
        self.成分
    }
}
