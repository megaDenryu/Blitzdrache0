//! @explain @purpose @coupled 焼き上げた表をCPU側で保持して補間で参照する型を所有するモジュール。担当するのは、表の中身の保持と、任意の条件に対する
//! 双一次補間のサンプリングである。
//!
//! GPUのサンプラーと同じ補間をCPUで持つのは、後段の積分(多重散乱・スカイビュー・空中遠近)が前段の表を参照するため、
//! 参照の仕方まで揃えないと積分の結果がGPUと食い違うからである。補間そのものは`bilinear`がこのモジュールの内側で持つ。

mod bilinear;
pub(in crate::atmosphere) mod skyview_table;
#[path = "table/多重散乱表.rs"]
pub(in crate::atmosphere) mod 多重散乱表;
#[path = "table/透過率表.rs"]
pub(in crate::atmosphere) mod 透過率表;
