use super::ランチャーの行の色の組def::{self as 色の組, ランチャーの行の色の組};
use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{スタイル, 枠線の色, 角丸画素};

/// @explain 一覧の行の見た目の区別。選んでいるか、マウスを乗せているかで決まり、行の下地の色と枠線が変わる。開けない行の色は、開けるかを合わせて決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ランチャーの行の見た目 {
    /// @explain 選んでおらず、マウスも乗せていない。
    通常,
    /// @explain 選んでおらず、マウスを乗せている。
    マウスを乗せた,
    /// @explain 選んでいて、マウスは乗せていない。
    選んでいる,
    /// @explain 選んでいて、マウスを乗せている。
    選んでいてマウスを乗せた,
}
impl M不変Data for ランチャーの行の見た目 {}
impl MValueObject for ランチャーの行の見た目 {}
impl ランチャーの行の見た目 {
    pub(super) const fn 選んでいるか(self) -> bool {
        matches!(self, Self::選んでいる | Self::選んでいてマウスを乗せた)
    }
    /// @contract @explain 下地と文字の色の組。下地と文字は組で決め、別々に決めない。
    pub(super) const fn 行の色の組(self, 開けるか: bool) -> ランチャーの行の色の組 {
        match (開けるか, self) {
            (true, Self::通常) => 色の組::通常,
            (true, Self::マウスを乗せた) => 色の組::乗せた,
            (true, Self::選んでいる) => 色の組::選んでいる,
            (true, Self::選んでいてマウスを乗せた) => 色の組::選んでいてマウスを乗せた,
            (false, Self::通常) => 色の組::開けない通常,
            (false, Self::マウスを乗せた) => 色の組::開けない乗せた,
            (false, Self::選んでいる) => 色の組::開けない選んでいる,
            (false, Self::選んでいてマウスを乗せた) => 色の組::開けない選んでいてマウスを乗せた,
        }
    }
    /// @explain 行の下地を包む枠に当てる装飾。選んでいる行は、枠線を選択の縁の色にする。
    pub(super) const fn 行の装飾(self, 開けるか: bool) -> スタイル {
        スタイル {
            背景色: Some(self.行の色の組(開けるか).下地),
            枠線色: Some(if self.選んでいるか() { 枠線の色::テーマの選択の縁の色 } else { 枠線の色::テーマの線の色 }),
            角丸: Some(角丸画素(6)),
            ..スタイル::無指定
        }
    }
}
