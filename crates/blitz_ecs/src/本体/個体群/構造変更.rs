//! 構造変更: 処理の途中の生成・破棄・個体構成要素の追加と削除を予約の列へ積み、反映の境界でセッション型が置き場へ適用する仕組み。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断7」。

#[path = "構造変更/apply.rs"]
mod apply;
#[path = "構造変更/error.rs"]
mod error;
#[path = "構造変更/予約の破棄.rs"]
mod 予約の破棄;
#[cfg(test)]
#[path = "構造変更/削除tests.rs"]
mod 削除tests;
#[cfg(test)]
#[path = "構造変更/取り消しtests.rs"]
mod 取り消しtests;
#[path = "構造変更/型を指定せずに追加できる個体構成要素の値def.rs"]
mod 型を指定せずに追加できる個体構成要素の値def;
#[cfg(test)]
#[path = "構造変更/構造変更tests.rs"]
mod 構造変更tests;
#[path = "構造変更/構造変更の予約def.rs"]
mod 構造変更の予約def;
#[path = "構造変更/構造変更の反映def.rs"]
mod 構造変更の反映def;
#[path = "構造変更/構造変更の反映の結果def.rs"]
mod 構造変更の反映の結果def;
#[path = "構造変更/構造変更の命令def.rs"]
mod 構造変更の命令def;

pub use error::構造変更の予約Error;
pub use 構造変更の予約def::構造変更の予約;
pub use 構造変更の反映def::構造変更の反映;
pub use 構造変更の反映の結果def::構造変更の反映の結果;
