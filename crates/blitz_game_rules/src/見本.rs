//! 見本: ゲームの物の型とゲームのコンポーネントの derive の書き方を示す見本の区画。実験物(世界の建物と動物)とは別に置き、どのゲームの規則も使わない。
//!
//! ゲームのコンポーネントは `扉の動き`(角度と長さの欄。単位を付けた範囲と旧名の属性を使う)と `札`(文・選択肢・番号の欄)の2つである。
//! ゲームの物の型は `扉`(自分の値・任意の欄・入れ子のゲームの物・エディターで結ぶ参照)と `取っ手`(自分の値)と `スイッチ`(部分木から集めた物)の3つであり、欄の4種類がどれも1回は出る。
//! 差し込み口の条件に使う trait は `開閉できる` であり、ゲームの物の型の `通用口` が実装する。
//! 欄の型は値オブジェクトにし、目録に書く欄の型の実装を feature editor のときだけ書く。選択肢の欄の型(`札の色`)は、欄の選択肢の derive が実装を書く。
//! 目録に載せる型の一覧は `目録に載せる型list` にある。
//! 見本は derive の展開の検査を兼ねる。目録の側の実装は feature editor を付けたときだけビルドされるので、見本は feature editor を付けてビルドする(`cargo xtask verify` の静的解析の段階が付ける)。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11、`_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5。

#[path = "見本/スイッチdef.rs"]
mod スイッチdef;
#[path = "見本/取っ手def.rs"]
mod 取っ手def;
#[path = "見本/扉def.rs"]
mod 扉def;
#[path = "見本/扉の動きdef.rs"]
mod 扉の動きdef;
#[path = "見本/扉の開く幅def.rs"]
mod 扉の開く幅def;
#[path = "見本/扉の開く角度def.rs"]
mod 扉の開く角度def;
#[path = "見本/札def.rs"]
mod 札def;
#[path = "見本/札の文def.rs"]
mod 札の文def;
#[path = "見本/札の番号def.rs"]
mod 札の番号def;
#[path = "見本/札の色def.rs"]
mod 札の色def;

#[path = "見本/開閉できるdef.rs"]
mod 開閉できるdef;
#[path = "見本/通用口def.rs"]
mod 通用口def;

pub use 開閉できるdef::{開閉できる, 開閉できるの目録の印};
pub use 通用口def::通用口;
pub use スイッチdef::スイッチ;
pub use 取っ手def::取っ手;
pub use 扉def::扉;
pub use 扉の動きdef::扉の動き;
pub use 扉の開く幅def::扉の開く幅;
pub use 扉の開く角度def::扉の開く角度;
pub use 札def::札;
pub use 札の文def::札の文;
pub use 札の番号def::札の番号;
pub use 札の色def::札の色;

/// 差し込み口の条件と、その条件を満たす見本の型を目録へ足す。
#[cfg(feature = "editor")]
pub fn with差し込み口の見本(一覧: blitz_game_catalog::目録に載せる型List) -> blitz_game_catalog::目録に載せる型List {
    一覧.with型::<開閉できるの目録の印>().with型::<通用口>()
}
