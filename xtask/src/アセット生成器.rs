//! アセット生成器の起こし方の共通語彙: xtaskの5つの入口が`blitz_asset_compiler`のexampleを起こすときに使う型の集まり。
//!
//! 層と依存の向きを先に決める。ここは入口を1つも知らず、入口の側だけがここを知る。
//! 実測では5つの入口がそれぞれ`Command::new("cargo")`から書き起こしており、example名の文字列が5箇所、
//! 「起動に失敗」「終了コードで失敗」の文面が5組に散っていた。文字列が散ると、生成器の置き場を変える改定が
//! 5箇所の同時変更になり、直し漏れた入口だけが静かに動かなくなる。
//!
//! 焼ける世界の数え上げは`world_name`が持つ。これが生成器の語彙であるのは、文字列の正本が生成器側にあり、
//! 焼ける対象として渡せるものの集合を決めるのが生成器だからである。
//! 何を生成させるかは`specification`が選択肢で数え上げ、生成器へ渡す語の並びは`arguments`が、
//! 1回ぶんの起動は`launch`が、破れの型は`error`が持つ。

#[path = "アセット生成器/arguments.rs"]
mod arguments;
#[path = "アセット生成器/error.rs"]
mod error;
#[path = "アセット生成器/launch.rs"]
mod launch;
#[path = "アセット生成器/specification.rs"]
mod specification;
#[path = "アセット生成器/世界名def.rs"]
mod 世界名def;
#[path = "アセット生成器/同居植生の個体数def.rs"]
mod 同居植生の個体数def;
#[path = "アセット生成器/検査するファイルlistdef.rs"]
mod 検査するファイルlistdef;
#[path = "アセット生成器/起動コマンド.rs"]
mod 起動コマンド;

pub use error::生成器の起動Error;
pub use launch::アセット生成器の起動;
pub use specification::生成の指定;
pub use 世界名def::世界名;
pub use 同居植生の個体数def::同居植生の個体数;
pub use 検査するファイルlistdef::検査するファイルList;
