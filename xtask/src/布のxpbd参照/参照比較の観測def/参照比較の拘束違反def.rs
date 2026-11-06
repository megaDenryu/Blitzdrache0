//! 参照比較の拘束違反: 布XPBD参照比較の行(拘束違反)から採る値。長い実行の終わりでのGPUとCPUの拘束違反の二乗平均平方根を持つ。

pub(in super::super) struct 参照比較の拘束違反 {
    pub(in super::super) gpuの拘束違反: f64,
    pub(in super::super) cpuの拘束違反: f64,
}
