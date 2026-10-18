//! blitz_simの回帰テストの置き場。
//!
//! 変わらない境界として宣言したクレートの中の項目:
//! - 接触の解の組み立て(`contact::batch_builder::接触拘束のバッチの組み立て`・`contact::接触に参加する剛体def::接触に参加する剛体`・`contact::normal_tangential_system::接触点集合の法線と接線の連立方程式`・`contact::normal_tangential_system::相補条件を満たした候補`・`contact::静止摩擦::接線のラグランジュ乗数`): 法線の向きの規約を守り、同じ入力から同じ順序のバッチを作り、連立方程式の解は点の並びに依らず、静止摩擦は合力の大きさで円錐の内外を判定し、有効な点の数の階層で打ち切る走査は全走査と同じ有効集合と同時解を返す。
//! - 接触の倍精度の参照計算(`contact::normal_tangential_system::倍精度の参照計算`): 単精度の連立方程式と同じ式を倍精度で解き、単精度の解法の答えと比べる正しさの物差しになる。

#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/仕様.rs"]
mod 仕様;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/一刻みの工程の運動量test準備.rs"]
pub(crate) mod 一刻みの工程の運動量test準備;
#[path = "テストツール/全走査の正典test準備.rs"]
pub(crate) mod 全走査の正典test準備;
#[path = "テストツール/剛体のgpuバッファtest準備.rs"]
pub(crate) mod 剛体のgpuバッファtest準備;
#[path = "テストツール/参照計算test準備.rs"]
pub(crate) mod 参照計算test準備;
#[path = "テストツール/姿勢test準備.rs"]
pub(crate) mod 姿勢test準備;
#[path = "テストツール/接触のテストのパイプラインの場面test準備.rs"]
pub(crate) mod 接触のテストのパイプラインの場面test準備;
#[path = "テストツール/接触物性test準備.rs"]
pub(crate) mod 接触物性test準備;
#[path = "テストツール/擬似乱数test準備.rs"]
pub(crate) mod 擬似乱数test準備;
#[path = "テストツール/無作為の連立方程式test準備.rs"]
pub(crate) mod 無作為の連立方程式test準備;
#[path = "テストツール/箱の塔の場面test準備.rs"]
pub(crate) mod 箱の塔の場面test準備;
#[path = "テストツール/衝撃の速度段階test準備.rs"]
pub(crate) mod 衝撃の速度段階test準備;
#[path = "テストツール/布の参照計算test準備.rs"]
pub(crate) mod 布の参照計算test準備;
#[path = "テストツール/浮動小数点の許容差test準備.rs"]
pub(crate) mod 浮動小数点の許容差test準備;
