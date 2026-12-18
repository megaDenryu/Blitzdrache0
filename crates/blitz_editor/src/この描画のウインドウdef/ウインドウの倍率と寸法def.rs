//! @explain @purpose ウインドウの倍率と寸法: 1つのウインドウについて、egui がその描画で図形の分割に使った論理画素あたりの物理画素数と、そのウインドウの物理寸法の組。
//! 欄が知らせる論理の矩形を、その欄を置いたウインドウの物理画素へ写すときに、倍率と、矩形を収める寸法をいつも一緒に使うため、1つの値で持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::論理画素あたりの物理画素数;
use blitz_render::ウインドウ寸法;

/// @explain ウインドウの倍率と寸法とは、1つのウインドウについて、egui がその描画で図形の分割に使った論理画素あたりの物理画素数と、そのウインドウの物理寸法の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ウインドウの倍率と寸法 {
    倍率: 論理画素あたりの物理画素数,
    寸法: ウインドウ寸法,
}

impl M不変Data for ウインドウの倍率と寸法 {}
impl MValueObject for ウインドウの倍率と寸法 {}

impl ウインドウの倍率と寸法 {
    pub(crate) fn new(倍率: 論理画素あたりの物理画素数, 寸法: ウインドウ寸法) -> Self {
        Self { 倍率, 寸法 }
    }

    pub(crate) fn 倍率(&self) -> 論理画素あたりの物理画素数 {
        self.倍率
    }

    pub(crate) fn 寸法(&self) -> ウインドウ寸法 {
        self.寸法
    }
}
