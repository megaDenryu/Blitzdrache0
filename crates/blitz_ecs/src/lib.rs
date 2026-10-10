//! ゲーム世界の個体群の基盤。実行時個体IDと生存台帳・個体構成要素の標識となる`trait`と疎な集合の置き場・型を消した置き場の集まりを持つ個体群・
//! 問い合わせが返す5つの借りの型・構造変更の予約とセッション型の反映、から成る。
//!
//! このクレートが公開する型名・メソッド名・フィールド名はすべて日本語であり、設計方式の略称である ECS は
//! クレート名にだけ現れる。一般的なECSの抽象名をこのクレートの中の識別子として使うことは
//! `cargo xtask conform` が機械で禁じる。
//!
//! `#[cfg(test)]` の下にある素朴な置き場(`naive_baseline`)は、疎な集合の数字と並べる比較対象として測るためだけの実装であり、本番の置き場ではない。
//!
//! 注意: このクレートは thiserror 以外の何も知らない。具体ゲームの型も、物理・描画・アセットの型も知らない。
//! 依存の向きは `xtask/src/conform/dependency_whitelist/ledger.rs` の白リストが機械で強制する。
//!
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`。用語は `_doc/計画/ユビキタス言語.md`
//! 「ゲーム世界の個体と個体構成要素の語彙」に従う。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod borrow;
#[path = "個体構成要素の型ごとの件数と占有量def.rs"]
mod 個体構成要素の型ごとの件数と占有量def;
#[path = "個体構成要素def.rs"]
mod 個体構成要素def;
#[path = "個体構成要素の置き場def/mod.rs"]
mod 個体構成要素の置き場def;
#[path = "型を消した置き場def.rs"]
mod 型を消した置き場def;
#[path = "生存台帳エラーdef.rs"]
mod 生存台帳エラーdef;
#[path = "生存台帳def.rs"]
mod 生存台帳def;
#[cfg(test)]
#[path = "生存台帳tests.rs"]
mod 生存台帳tests;
#[path = "生存台帳のスロットdef.rs"]
mod 生存台帳のスロットdef;
#[path = "個体の生存状態def.rs"]
mod 個体の生存状態def;
#[cfg(test)]
#[path = "素朴な個体構成要素の置き場def.rs"]
mod 素朴な個体構成要素の置き場def;
#[cfg(test)]
#[path = "素朴な置き場の計測.rs"]
mod 素朴な置き場の計測;
#[cfg(test)]
#[path = "素朴な置き場の見本.rs"]
mod 素朴な置き場の見本;
#[cfg(test)]
#[path = "素朴な置き場tests.rs"]
mod 素朴な置き場tests;
mod population;
#[path = "ゲーム世界の実行時個体iddef.rs"]
mod ゲーム世界の実行時個体iddef;
#[cfg(test)]
#[path = "疎な集合の計測/mod.rs"]
mod 疎な集合の計測;
#[path = "個体構成要素の置き場listdef.rs"]
mod 個体構成要素の置き場listdef;

pub use borrow::{一型を可変に借りる借り, 一型を読みもう一型を可変に借りる借り, 一型を読む借り, 二型を可変に借りる借り, 二型を読む借り};
pub use 個体構成要素の型ごとの件数と占有量def::個体構成要素の型ごとの件数と占有量;
pub use 個体構成要素def::個体構成要素;
pub use 個体構成要素の置き場def::{個体構成要素の置き場, 個体構成要素の追加Error};
pub use 生存台帳エラーdef::生存台帳エラー;
pub use 生存台帳def::生存台帳;
pub use 個体の生存状態def::個体の生存状態;
pub use population::構造変更::{構造変更の予約, 構造変更の予約Error, 構造変更の反映, 構造変更の反映の結果};
pub use population::{ゲーム世界の個体群, 実行時個体IDの発行口, 読みながら構造変更を予約する借り};
pub use ゲーム世界の実行時個体iddef::ゲーム世界の実行時個体ID;
