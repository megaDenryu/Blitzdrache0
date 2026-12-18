//! @explain @purpose @external 重ね描きの頂点の色。画面にそのまま出す色を、sRGBで符号化した8ビットの赤・緑・青と、不透明度の4成分で持つ。
//! sRGBの値で持つのは、提示画像がsRGB形式であり、この値を渡せば照明も露出も明るさの圧縮も通らずに同じ値が画面に出るためである
//! (シェーダーが線形の値へ戻して書き、提示画像への書き込みがsRGBへ符号化し直す。開発用UIの色と同じ扱いである)。
//! 不透明度は透過で重ねる比率であり、255で下の絵を完全に覆う。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 重ね描きの色 {
    成分: [u8; 4], // sRGBで符号化した赤・緑・青と、不透明度
}

impl 重ね描きの色 {
    /// @contract `成分`はsRGBで符号化した赤・緑・青と不透明度の順である。
    pub const fn from赤緑青と不透明度(成分: [u8; 4]) -> Self {
        Self { 成分 }
    }

    /// @explain GPU境界: 頂点バッファへ並べる4バイト。
    pub(crate) const fn 頂点バッファへ並べる成分(self) -> [u8; 4] {
        self.成分
    }
}
