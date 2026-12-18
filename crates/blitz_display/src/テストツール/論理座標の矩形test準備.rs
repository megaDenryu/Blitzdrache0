//! @explain 論理座標の矩形の物理画素への変換をテストするファイルが共有する材料。矩形と倍率とウインドウ寸法を組む。

use blitz_render::ウインドウ寸法;

use crate::アプリのウインドウdef::{論理座標の矩形, 論理画素あたりの物理画素数};

pub(crate) fn 矩形(最小: [f32; 2], 最大: [f32; 2]) -> 論理座標の矩形 {
    let eguiの矩形 = egui::Rect::from_min_max(egui::pos2(最小[0], 最小[1]), egui::pos2(最大[0], 最大[1]));
    論理座標の矩形::try_from_eguiの矩形(eguiの矩形).unwrap_or_else(|エラー| panic!("テストの矩形を作れなかった: {エラー}"))
}

pub(crate) fn 倍率(値: f32) -> 論理画素あたりの物理画素数 {
    論理画素あたりの物理画素数::from_eguiの実行の倍率(値)
}

pub(crate) fn 大きなウインドウ() -> ウインドウ寸法 {
    ウインドウ寸法::new(1920, 1080)
}
