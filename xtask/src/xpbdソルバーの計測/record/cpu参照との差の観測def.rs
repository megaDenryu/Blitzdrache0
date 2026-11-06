//! CPU参照との差の観測: 方式の観測のうち、報告のCPU参照との差の行(XPBDのCPU参照との差)から採る値。短い実行でのCPUの参照計算との位置と乗数の差を持つ。

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct CPU参照との差の観測 {
    pub(in super::super) 比較の刻み数: u64,
    pub(in super::super) 位置の最大差: f64,
    pub(in super::super) 位置の平均差: f64,
    pub(in super::super) 乗数の最大差: f64,
    pub(in super::super) 乗数の平均差: f64,
}
