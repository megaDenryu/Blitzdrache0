//! ベイ格子の層。担当するのは、建物エディターが編集する升目の複体の語彙と、その格子を組み立て手順へ写す変換である。
//!
//! 升目1つが一間四方の骨格1件にあたり、升目の4つの側面が壁のはめ口に、升目の床が床のはめ口に、
//! 真上に升目の無い升目の上面が屋根の受け口にあたる。**格子は升目の間隔も階高も持たない。**
//! どこへ置かれるかは接合点の宣言だけが決めるためであり、画面で見る縮尺はエディターの責務である。
//!
//! この束が知ってよいのは`joint`と`part`と`expansion`の組み立て手順だけである。ファイルも直列化も
//! 画面も知らない。変換は接合点の宣言を1つも読まない純粋計算であり、同じ格子と同じ部品の識別子からは常に同じ手順が出る。
//!
//! 組み立て規則(`expansion`の`一間四方の骨格の規則`)と分けるのは、決め方が違うためである。規則は候補を並べて
//! 種から引き、連なりしか表せない。格子は人が1つずつ選んだ結果を持ち、分岐する任意の木を表せる。
//! 参照: `_doc/計画/エディターからゲームまでの統合の作戦.md`

#[path = "ベイ格子def/cell.rs"]
mod cell;
#[path = "ベイ格子def/error.rs"]
mod error;
#[path = "ベイ格子def/grid.rs"]
mod grid;
#[path = "ベイ格子def/ornament.rs"]
mod ornament;
#[path = "ベイ格子def/recipe_conversion.rs"]
mod recipe_conversion;
#[path = "ベイ格子def/side_face.rs"]
mod side_face;
#[path = "ベイ格子def/はめ口の埋め方.rs"]
mod はめ口の埋め方;
#[path = "ベイ格子def/ベイ格子の検査.rs"]
mod ベイ格子の検査;
#[path = "ベイ格子def/ベイ格子の組み手def.rs"]
mod ベイ格子の組み手def;
#[path = "ベイ格子def/升目の座標def.rs"]
mod 升目の座標def;
#[path = "ベイ格子def/升目の水平な面.rs"]
mod 升目の水平な面;
#[path = "ベイ格子def/升目の表.rs"]
mod 升目の表;
#[path = "ベイ格子def/升目をつなぐ木def.rs"]
mod 升目をつなぐ木def;
#[path = "ベイ格子def/接合点の名前の表記.rs"]
mod 接合点の名前の表記;
#[path = "ベイ格子def/木に張った升目def.rs"]
mod 木に張った升目def;
#[path = "ベイ格子def/置かれた骨格へ壁と飾りを積む係def.rs"]
mod 置かれた骨格へ壁と飾りを積む係def;
#[path = "ベイ格子def/親からの継ぎ方def.rs"]
mod 親からの継ぎ方def;
#[path = "ベイ格子def/骨格方式の役割ごとの部品の識別子def.rs"]
mod 骨格方式の役割ごとの部品の識別子def;
#[path = "ベイ格子def/骨格方式の役割ごとの部品の識別子の組み手def.rs"]
mod 骨格方式の役割ごとの部品の識別子の組み手def;
#[path = "ベイ格子def/骨格方式の部品の役割def.rs"]
mod 骨格方式の部品の役割def;

#[cfg(test)]
#[path = "ベイ格子def/grid_recipe_tests.rs"]
mod grid_recipe_tests;
#[cfg(test)]
#[path = "ベイ格子def/ornament_recipe_tests.rs"]
mod ornament_recipe_tests;
/// 骨格方式の試験(`crates/blitz_assembly/src/expansion/骨格方式tests.rs`)が、格子から作った手順と規則から作った
/// 手順の配置表を突き合わせるために材料を借りる。展開の層のカタログがそちらにあるためである。
#[cfg(test)]
#[path = "ベイ格子def/ベイ格子test準備.rs"]
pub(crate) mod ベイ格子test準備;
#[cfg(test)]
#[path = "ベイ格子def/ベイ格子の棄却tests.rs"]
mod ベイ格子の棄却tests;
#[cfg(test)]
#[path = "ベイ格子def/値の棄却tests.rs"]
mod 値の棄却tests;

pub use cell::升目の宣言;
pub use error::ベイ格子の生成Error;
pub use grid::ベイ格子;
pub use ornament::{壁の外面へ付ける飾り, 煙突の段数};
pub use side_face::升目の側面;
pub use はめ口の埋め方::{はめ口の値, 壁Kind};
pub use ベイ格子の組み手def::ベイ格子の組み手;
pub use 升目の座標def::升目の座標;
pub use 升目の水平な面::{升目の屋根, 升目の床};
pub use 骨格方式の役割ごとの部品の識別子def::骨格方式の役割ごとの部品の識別子;
pub use 骨格方式の役割ごとの部品の識別子の組み手def::骨格方式の役割ごとの部品の識別子の組み手;
pub use 骨格方式の部品の役割def::骨格方式の部品の役割;
