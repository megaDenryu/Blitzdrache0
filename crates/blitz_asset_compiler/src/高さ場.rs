//! 高さ場: チャンクごとの高さ格子を1枚に貼り合わせて、実行中に高さを参照できる形へ焼く経路。
//! 地形メッシュを焼く経路(`terrain`)と同じ高さ格子を材料にし、同じ格子から絵と高さの両方を導く。
//! 参照: `_doc/計画/ユビキタス言語/エディター/ゲーム制作/確定した語.md`「高さ場」、`_doc/設計/アセット実行時形式.md`「高さ場内容の版1」

#[path = "高さ場/assemble.rs"]
mod assemble;
#[path = "高さ場/compile.rs"]
mod compile;
#[path = "高さ場/error.rs"]
mod error;
#[path = "高さ場/チャンクの矩形def.rs"]
mod チャンクの矩形def;
#[path = "高さ場/貼り合わせた格子の並びdef.rs"]
mod 貼り合わせた格子の並びdef;
#[path = "高さ場/軸ごとの分割.rs"]
mod 軸ごとの分割;
#[cfg(test)]
#[path = "高さ場/高さ場tests.rs"]
mod 高さ場tests;

pub use assemble::try_チャンクごとの高さ格子から高さ場を組み立てる;
pub use compile::{try_高さ場アセットをコンパイルする, コンパイル済み高さ場};
pub use error::高さ場のコンパイルError;
