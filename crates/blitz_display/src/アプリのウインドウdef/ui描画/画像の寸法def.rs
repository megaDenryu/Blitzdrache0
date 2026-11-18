//! 画像内の横と縦の画素数を保持する。レンダラーが受ける整数の範囲への変換は、寸法を持つこの型の境界で行う。

use blitz_design::{MValueObject, M不変Data};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct 画像の寸法 {
    画素数: [usize; 2],
}

impl M不変Data for 画像の寸法 {}
impl MValueObject for 画像の寸法 {}

// eguiの画像の画素数の組を、レンダラーが受ける整数の範囲へ変える。画像の寸法も画像内の位置も、この1か所で変える。収まらないのは、GPUの最大寸法に収まるはずのeguiの画像の不変条件が破れたときである。
pub(super) fn to_u32の画素数(画素数: [usize; 2]) -> [u32; 2] {
    画素数.map(|値| u32::try_from(値).unwrap_or_else(|_| panic!("UIテクスチャの画素数がu32に収まらない(eguiの画像の不変条件が破れた): {値}")))
}

impl 画像の寸法 {
    pub(super) fn from_eguiの寸法(画素数: [usize; 2]) -> Self {
        Self { 画素数 }
    }

    pub(super) fn 画素数(self) -> [usize; 2] {
        self.画素数
    }

    pub(super) fn try_画素からuiテクスチャ素材を作る(self, rgba8: Vec<u8>) -> Result<blitz_render::UIテクスチャ素材, blitz_render::UIテクスチャ素材の生成Error> {
        let [幅, 高さ] = to_u32の画素数(self.画素数);
        blitz_render::UIテクスチャ素材::try_new(幅, 高さ, rgba8)
    }
}
