//! @purpose @explain egui の実行が出したテクスチャの差分と、その実行の論理画素あたりの物理画素数を保持する。空の差分も、その倍率が使われていることを表す。

use blitz_design::M不変Data;

use super::論理画素あたりの物理画素数;

// @explain ui実行のテクスチャ差分とは、1回の egui の実行が出した画像の差分と、その画像の倍率を区別する論理画素あたりの物理画素数の組である。
#[derive(Clone)]
pub(in crate::アプリのウインドウdef) struct UI実行のテクスチャ差分 {
    差分: egui::TexturesDelta,
    倍率: 論理画素あたりの物理画素数,
}

impl M不変Data for UI実行のテクスチャ差分 {}

impl UI実行のテクスチャ差分 {
    // @explain egui の1回の実行の出力から、差分とその実行の論理画素あたりの物理画素数を取り出して組にする。
    pub(in crate::アプリのウインドウdef) fn from_eguiのテクスチャ差分と実行時の論理画素あたりの物理画素数(差分: egui::TexturesDelta, 実行時の論理画素あたりの物理画素数: f32) -> Self {
        Self {
            差分,
            倍率: 論理画素あたりの物理画素数::from_eguiの実行の倍率(実行時の論理画素あたりの物理画素数),
        }
    }

    pub(super) fn 差分(&self) -> &egui::TexturesDelta {
        &self.差分
    }

    pub(in crate::アプリのウインドウdef) fn 倍率(&self) -> 論理画素あたりの物理画素数 {
        self.倍率
    }
}
