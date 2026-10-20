//! 論理座標の矩形の物理画素への変換を確かめるテストが共有する材料。矩形と倍率とウィンドウ寸法を組む。

use blitz_render::ウィンドウ寸法;

use crate::アプリのウインドウdef::{点あたり画素数, 論理座標の矩形};

pub(crate) fn 矩形(最小: [f32; 2], 最大: [f32; 2]) -> 論理座標の矩形 {
    let eguiの矩形 = egui::Rect::from_min_max(egui::pos2(最小[0], 最小[1]), egui::pos2(最大[0], 最大[1]));
    論理座標の矩形::try_from_eguiの矩形(eguiの矩形).unwrap_or_else(|誤り| panic!("テストの矩形を作れなかった: {誤り}"))
}

pub(crate) fn 倍率(値: f32) -> 点あたり画素数 {
    点あたり画素数::from_eguiの実行の倍率(値)
}

pub(crate) fn 大きなウィンドウ() -> ウィンドウ寸法 {
    ウィンドウ寸法::new(1920, 1080)
}
