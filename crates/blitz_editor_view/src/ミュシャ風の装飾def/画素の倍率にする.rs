//! @explain 画素の倍率にする。SengenEgui の拡大率を、装飾クレート(`blitz_art_nouveau_ornament_egui`)の画素の倍率にする工程。受け取るのは拡大率、返すのは上限を2に抑えた画素の倍率。枠の描き手と部品の描き手が共に使う。

use blitz_art_nouveau_ornament_egui::装飾の図形::画素の倍率;
use sengen_egui::拡大率;

const 拡大率の上限: f32 = 2.0; // 曲線を分ける細かさを抑える。モックの成長の時計が画素の倍率に置く上限と同じ

/// @explain 拡大率の上限を2に抑えて、画素の倍率にする。
pub(super) fn 画素の倍率にする(元: 拡大率) -> 画素の倍率 {
    画素の倍率::from点あたりの画素数(元.eguiへ渡す値().min(拡大率の上限))
}
