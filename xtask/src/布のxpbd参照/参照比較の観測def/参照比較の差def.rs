//! 参照比較の差: 布XPBD参照比較の行(差)から採る値。CPU参照との位置と乗数(距離・目標・曲げ)の最大差と、読み戻した値がすべて有限かを持つ。

pub(in super::super) struct 参照比較の差 {
    pub(in super::super) 位置の最大差: f64,
    pub(in super::super) 乗数の最大差: f64,
    pub(in super::super) 目標拘束の乗数の最大差: f64,
    pub(in super::super) 曲げ拘束の乗数の最大差: f64,
    pub(in super::super) 全て有限か: bool,
}
