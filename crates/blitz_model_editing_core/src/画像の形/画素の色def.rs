//! 画素の色: 画像の画素1つの色。sRGB で符号化した赤・緑・青と、不透明度の4成分(各8ビット)を持つ。

use blitz_design::{MValueObject, M不変Data};

/// 画素の色とは、画像の画素1つの色であり、sRGB で符号化した赤・緑・青と、不透明度の4つの成分(各8ビット)の組のことである。画像の区画の画素の列(RGBA8)の1画素と同じ値である。
/// 4つの成分は同じ種類の数なので、既定の値(不透明の黒)から `with〜` で1つずつ置き換えて作る。光の強さに比例する色は `線形の色` であり、この型と取り違えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 画素の色 {
    赤: u8,
    緑: u8,
    青: u8,
    不透明度: u8,
}

impl M不変Data for 画素の色 {}
impl MValueObject for 画素の色 {}

/// 既定の画素の色は不透明の黒(赤・緑・青が0、不透明度が255)である。
impl Default for 画素の色 {
    fn default() -> Self {
        Self { 赤: 0, 緑: 0, 青: 0, 不透明度: u8::MAX }
    }
}

impl 画素の色 {
    // 画像の区画の画素の列(RGBA8)の1画素の4バイトから作る。バイトの並び順は赤・緑・青・不透明度の順であり、`成分` と同じである。
    pub(super) fn from画素のバイト(バイト: [u8; 4]) -> Self {
        let [赤, 緑, 青, 不透明度] = バイト;
        Self { 赤, 緑, 青, 不透明度 }
    }

    /// 赤の成分を置き換えた色。
    #[must_use]
    pub fn with赤(self, 赤: u8) -> Self {
        Self { 赤, ..self }
    }

    /// 緑の成分を置き換えた色。
    #[must_use]
    pub fn with緑(self, 緑: u8) -> Self {
        Self { 緑, ..self }
    }

    /// 青の成分を置き換えた色。
    #[must_use]
    pub fn with青(self, 青: u8) -> Self {
        Self { 青, ..self }
    }

    /// 不透明度を置き換えた色。
    #[must_use]
    pub fn with不透明度(self, 不透明度: u8) -> Self {
        Self { 不透明度, ..self }
    }

    /// 赤・緑・青・不透明度の順の4成分。画像の区画の画素の列へ写すときに使う。
    pub fn 成分(&self) -> [u8; 4] {
        [self.赤, self.緑, self.青, self.不透明度]
    }
}
