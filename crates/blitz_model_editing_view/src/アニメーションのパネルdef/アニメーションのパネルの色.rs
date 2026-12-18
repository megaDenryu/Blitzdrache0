//! @purpose @coupled アニメーションのパネルの色: 骨の行の図に使う色。暗いテーマの上で見分けやすい色を、名前の付いた関数として1か所に集める。
//! 選んでいるキーフレームの色は、タイムラインのパネルの選んでいるものと同じ `#f59e0b` にそろえ、色だけでなく枠の太さも変えることで見分けられるようにする。仮の位置(ドラッグのあいだ)の印は、不透明度を下げて薄く出す。

use sengen_egui::色;

/// @explain 骨の行の背景の色。選んでいる骨の行は明るくする。
pub(super) fn 行の背景の色(選んでいる骨か: bool) -> 色 {
    if 選んでいる骨か { 色::from_rgb(52, 56, 66) } else { 色::from_rgb(38, 40, 46) }
}

/// @explain キーフレームの印の塗りの色。仮の位置の印は薄くする。
pub(super) fn 印の塗りの色(仮の位置か: bool) -> 色 {
    色::from_rgba_unmultiplied(240, 200, 80, if 仮の位置か { 110 } else { 255 })
}

pub(super) fn 印の枠の色() -> 色 {
    色::from_rgba_unmultiplied(0, 0, 0, 153)
}

pub(super) fn 選んでいる印の枠の色() -> 色 {
    色::from_rgb(0xf5, 0x9e, 0x0b)
}

/// @explain 目盛りの線の色。骨の行の中では、薄く出す。
pub(super) fn 目盛りの線の色() -> 色 {
    色::from_rgba_unmultiplied(255, 255, 255, 36)
}
