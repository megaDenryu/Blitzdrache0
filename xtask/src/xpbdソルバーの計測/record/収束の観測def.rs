//! @explain 収束の観測: 方式の観測のうち、報告の収束の行(XPBD収束)から採る値。長い実行の終わりでの拘束違反と、値がすべて有限かを持つ。

use crate::acceptance::{判定Error, 判定の名前, 報告の行, 検収Error};

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 収束の観測 {
    pub(in super::super) gpuの拘束違反: f64, // 長い実行の終わりでの拘束違反の二乗平均平方根
    pub(in super::super) cpuの拘束違反: f64,
    pub(in super::super) 全て有限か: bool,
}

impl 収束の観測 {
    /// @explain 収束の行(見出し「XPBD収束」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            gpuの拘束違反: 行.try_parse等号で結ばれた語("GPUの拘束違反の二乗平均平方根")?,
            cpuの拘束違反: 行.try_parse等号で結ばれた語("CPUの拘束違反の二乗平均平方根")?,
            全て有限か: 行.try_等号で結ばれた文字列("全て有限")? == "はい",
        })
    }

    /// @contract 読み戻した位置と乗数がすべて有限であること。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check全て有限であること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("読み戻した位置と乗数の有限性").check真であること(self.全て有限か)
    }

    /// @contract GPUとCPUの拘束違反が有限であること。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check拘束違反が有限であること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        for (名前, 値) in [("GPUの拘束違反", self.gpuの拘束違反), ("CPUの拘束違反", self.cpuの拘束違反)] {
            名付ける(名前).check有限であること(値)?;
        }
        Ok(())
    }
}
