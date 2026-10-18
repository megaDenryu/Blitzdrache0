//! blitz_mathの回帰テストの置き場。

#[path = "テストツール/仕様.rs"]
mod 仕様;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/メートルの値からの生成test準備.rs"]
pub(crate) mod メートルの値からの生成test準備;
#[path = "テストツール/回転の角度の組test準備.rs"]
pub(crate) mod 回転の角度の組test準備;
#[path = "テストツール/射影の量test準備.rs"]
pub(crate) mod 射影の量test準備;
#[path = "テストツール/乱数の角速度test準備.rs"]
pub(crate) mod 乱数の角速度test準備;
#[path = "テストツール/方向test準備.rs"]
pub(crate) mod 方向test準備;
