//! blitz_asset_compilerの回帰テストの置き場。

#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/依存の内容ハッシュtest準備.rs"]
pub(crate) mod 依存の内容ハッシュtest準備;
#[path = "テストツール/地表層テクスチャ集test準備.rs"]
pub(crate) mod 地表層テクスチャ集test準備;
#[path = "テストツール/建物の格子のソースtest準備.rs"]
pub(crate) mod 建物の格子のソースtest準備;
#[path = "テストツール/植生の原型test準備.rs"]
pub(crate) mod 植生の原型test準備;
#[path = "テストツール/縮小段test準備.rs"]
pub(crate) mod 縮小段test準備;
#[path = "テストツール/試験置き場test準備.rs"]
pub(crate) mod 試験置き場test準備;
#[path = "テストツール/高さ場test準備.rs"]
pub(crate) mod 高さ場test準備;
