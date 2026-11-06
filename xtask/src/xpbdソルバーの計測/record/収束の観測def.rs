//! 収束の観測: 方式の観測のうち、報告の収束の行(XPBD収束)から採る値。長い実行の終わりでの拘束違反と、値がすべて有限かを持つ。

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 収束の観測 {
    pub(in super::super) gpuの拘束違反: f64, // 長い実行の終わりでの拘束違反の二乗平均平方根
    pub(in super::super) cpuの拘束違反: f64,
    pub(in super::super) 全て有限か: bool,
}
