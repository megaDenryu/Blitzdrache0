//! @explain CPU参照との差の観測: 方式の観測のうち、報告のCPU参照との差の行(XPBDのCPU参照との差)から採る値。短い実行でのCPUの参照計算との位置と乗数の差を持つ。

use crate::acceptance::{判定Error, 判定の名前, 報告の行, 検収Error};

/// @contract @see 乗数は1e-5キログラム・メートルの桁の量であり、実測の最大差4.8e-8の20倍の1e-6を許容にする。位置の許容は方式ごとに違うため、呼び出し側が渡す(根拠は`judgment`の冒頭にある)。
const 乗数の許容: f64 = 1.0e-6;

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct CPU参照との差の観測 {
    pub(in super::super) 比較の刻み数: u64,
    pub(in super::super) 位置の最大差: f64,
    pub(in super::super) 位置の平均差: f64,
    pub(in super::super) 乗数の最大差: f64,
    pub(in super::super) 乗数の平均差: f64,
}

impl CPU参照との差の観測 {
    /// @explain CPU参照との差の行(見出し「XPBDのCPU参照との差」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            比較の刻み数: 行.try_parse等号で結ばれた語("比較の刻み数")?,
            位置の最大差: 行.try_parse等号で結ばれた語("位置の最大差")?,
            位置の平均差: 行.try_parse等号で結ばれた語("位置の平均差")?,
            乗数の最大差: 行.try_parse等号で結ばれた語("乗数の最大差")?,
            乗数の平均差: 行.try_parse等号で結ばれた語("乗数の平均差")?,
        })
    }

    /// @contract 位置の最大差と乗数の最大差が許容に収まること。位置の許容(メートル)は方式ごとに呼び出し側が決める。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check許容に収まること(&self, 位置の許容メートル: f64, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("短い実行でのCPU参照との位置の最大差").check上限(self.位置の最大差, 位置の許容メートル)?;
        名付ける("短い実行でのCPU参照との乗数の最大差").check上限(self.乗数の最大差, 乗数の許容)
    }
}
