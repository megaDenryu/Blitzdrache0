//! blitz_simの回帰テストの置き場。

#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/剛体のgpuバッファtest準備.rs"]
pub(crate) mod 剛体のgpuバッファtest準備;
#[path = "テストツール/姿勢test準備.rs"]
pub(crate) mod 姿勢test準備;
#[path = "テストツール/表面流の刻みtest準備.rs"]
pub(crate) mod 表面流の刻みtest準備;
