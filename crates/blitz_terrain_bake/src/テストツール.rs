//! blitz_terrain_bakeの回帰テストの置き場。
//!
//! 変わらない境界として宣言したクレートの中の項目:
//! - 地形メッシュの組み立て(`terrain::surface::地形メッシュ組み立て`・`try_calc頂点添字`と`terrain::地形段諸元def::地形段諸元`): 段をまたいで辺が揃い、共有辺の頂点が一致する。

#[path = "テストツール/仕様.rs"]
mod 仕様;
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
