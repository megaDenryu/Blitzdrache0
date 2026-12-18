//! @explain @contract 編集サーバーの回帰テストの配置先。種類のフォルダ(往復・契約)と、2つ以上のファイルが使う準備だけを持つ。
//! 回帰テストは、公開の型とメソッド(ルーターの組み立てを含む)だけを通して、保管と契約の約束をテストする。
#![allow(clippy::unwrap_used)]
#![allow(non_snake_case)]

#[path = "テストツール/一時プロジェクトtest準備.rs"]
mod 一時プロジェクトtest準備;
#[path = "テストツール/保管庫test準備.rs"]
mod 保管庫test準備;
#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/楽曲test準備.rs"]
mod 楽曲test準備;

pub use 一時プロジェクトtest準備::一時プロジェクト;
pub use 保管庫test準備::保管庫を作る;
pub use 楽曲test準備::{名乗りを作る, 楽曲の例};
