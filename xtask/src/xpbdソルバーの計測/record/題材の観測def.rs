//! 題材の観測: 方式の観測のうち、報告の題材の行(XPBD並列方式計測)から採る値。計測した拘束グラフの規模と、準備にかかった時間を持つ。

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 題材の観測 {
    pub(in super::super) 点の数: u64,
    pub(in super::super) 拘束の数: u64,
    pub(in super::super) 色の数: u64,
    pub(in super::super) グラフ生成ミリ秒: f64,
    pub(in super::super) 前計算ミリ秒: f64,
}
