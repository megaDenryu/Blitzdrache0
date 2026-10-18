//! blitz_terrain_bakeの回帰テストの置き場。

#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/地形test準備.rs"]
pub(crate) mod 地形test準備;
#[path = "テストツール/重みのテクスチャtest準備.rs"]
pub(crate) mod 重みのテクスチャtest準備;
