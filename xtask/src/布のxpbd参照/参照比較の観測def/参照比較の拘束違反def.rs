//! @explain 参照比較の拘束違反: 布XPBD参照比較の行(拘束違反)から採る値。長い実行の終わりでのGPUとCPUの拘束違反の二乗平均平方根を持つ。

use crate::acceptance::{判定Error, 判定の名前, 報告の行, 検収Error};

pub(in super::super) struct 参照比較の拘束違反 {
    pub(in super::super) gpuの拘束違反: f64,
    pub(in super::super) cpuの拘束違反: f64,
}

impl 参照比較の拘束違反 {
    /// @explain 拘束違反の行(見出し「布XPBD参照比較の拘束違反」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            gpuの拘束違反: 行.try_parse等号で結ばれた語("GPUの拘束違反の二乗平均平方根")?,
            cpuの拘束違反: 行.try_parse等号で結ばれた語("CPUの拘束違反の二乗平均平方根")?,
        })
    }

    /// @explain 参照比較の要約の終わり。GPUとCPUの拘束違反を言う。
    pub(in super::super) fn 要約の断片(&self) -> String {
        format!("拘束違反はGPU{:.3e}・CPU{:.3e}", self.gpuの拘束違反, self.cpuの拘束違反)
    }

    /// @contract GPUとCPUの拘束違反の二乗平均平方根が有限であること。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check有限であること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("GPUの拘束違反の二乗平均平方根").check有限であること(self.gpuの拘束違反)?;
        名付ける("CPUの拘束違反の二乗平均平方根").check有限であること(self.cpuの拘束違反)
    }
}
