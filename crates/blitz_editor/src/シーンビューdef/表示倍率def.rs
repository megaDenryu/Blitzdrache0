//! @purpose @explain 表示倍率: OS の表示倍率(1論理画素が何物理画素にあたるか)を持ち、物理画素で測ったカーソルの動きを論理画素へ写す値。
//! 視点を回す感度と寄る量を論理画素で測るために使う。表示倍率が150%の画面でも、利用者が同じ論理画素だけマウスを動かせば同じだけ回るためである。
//! 起動したときの値はウインドウから読み、ウインドウを別の倍率の画面へ移したときは winit の倍率の変更の出来事から受け直す(起動したときの値は出来事として届かないため)。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::物理画素の実数;
use winit::window::Window;

/// @explain 表示倍率とは、OS の表示倍率を掛ける前の1論理画素が、掛けた後の何物理画素にあたるかを表す、正の有限の値のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 表示倍率 {
    倍率: f32,
}

impl M不変Data for 表示倍率 {}
impl MValueObject for 表示倍率 {}

impl 表示倍率 {
    /// @contract @explain winit が知らせた倍率から作る。単精度の正の有限の値に収まらなければ無い。
    pub(crate) fn fromウインドウの拡大率(倍率: f64) -> Option<Self> {
        let 倍率 = blitz_math::try_to単精度の無次元量(倍率).ok()?;
        (倍率.is_finite() && 倍率 > 0.0).then_some(Self { 倍率 })
    }

    /// @contract ウインドウが今いる画面の倍率を読む。
    /// 前提: winit はウインドウの倍率を常に正の有限の値で答える。外れた値は winit の不変条件が破れたことを表す。
    pub(crate) fn fromウインドウ(ウインドウ: &Window) -> Self {
        let 倍率 = ウインドウ.scale_factor();
        Self::fromウインドウの拡大率(倍率).unwrap_or_else(|| panic!("winit がウインドウの表示倍率を正の有限の値で答えなかった: {倍率}"))
    }

    pub(crate) fn to論理画素の数(self, 物理画素: 物理画素の実数) -> f32 {
        物理画素.物理画素の数() / self.倍率
    }
}
