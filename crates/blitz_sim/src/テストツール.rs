//! blitz_simの回帰テストの置き場。
//!
//! 変わらない境界として宣言したクレートの中の項目:
//! - 接触の解の組み立て(`contact::batch_builder::接触拘束のバッチの組み立て`・`contact::接触に参加する剛体def::接触に参加する剛体`・`contact::normal_tangential_system::接触点集合の法線と接線の連立方程式`・`contact::静止摩擦::接線のラグランジュ乗数`): 法線の向きの規約を守り、同じ入力から同じ順序のバッチを作り、連立方程式の解は点の並びに依らず、静止摩擦は合力の大きさで円錐の内外を判定する。

#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/一刻みの工程の運動量test準備.rs"]
pub(crate) mod 一刻みの工程の運動量test準備;
#[path = "テストツール/剛体のgpuバッファtest準備.rs"]
pub(crate) mod 剛体のgpuバッファtest準備;
#[path = "テストツール/参照計算test準備.rs"]
pub(crate) mod 参照計算test準備;
#[path = "テストツール/姿勢test準備.rs"]
pub(crate) mod 姿勢test準備;
#[path = "テストツール/接触の試験のパイプラインの場面test準備.rs"]
pub(crate) mod 接触の試験のパイプラインの場面test準備;
#[path = "テストツール/接触物性test準備.rs"]
pub(crate) mod 接触物性test準備;
#[path = "テストツール/箱の塔の場面test準備.rs"]
pub(crate) mod 箱の塔の場面test準備;
#[path = "テストツール/衝撃の速度段階test準備.rs"]
pub(crate) mod 衝撃の速度段階test準備;
#[path = "テストツール/表面流の刻みtest準備.rs"]
pub(crate) mod 表面流の刻みtest準備;
