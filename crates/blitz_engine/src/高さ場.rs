//! 高さ場: 世界の高さを実行中に参照できる形で持つアセットと、その問い合わせの口。
//! アセットコンパイラの入力にとどまる高さ格子とは別物であり、こちらは実行時形式に現れて実行中の問い合わせに答える。
//! 実行時形式のバイト列との往復は`asset/実行時形式/高さ場の版1`が実装し、その入口をこのモジュールから見せ直す。
//! 語彙が諸元・問い合わせ結果・読み口・3種類の失敗と多いため、クレート直下へ平坦に再エクスポートせずモジュールごと公開する。
//! 参照: `_doc/計画/ユビキタス言語/エディター/ゲーム制作/確定した語.md`「高さ場」、`_doc/設計/ゲーム制作アーキテクチャ.md`「判断7: 地図の正本を持ち、生成は2系統に分ける」

#[path = "高さ場/error.rs"]
mod error;
#[path = "高さ場/field.rs"]
mod field;
#[path = "高さ場/reader.rs"]
mod reader;
#[path = "高さ場/specification.rs"]
mod specification;
#[path = "高さ場/カプセルと地表の接触def.rs"]
mod カプセルと地表の接触def;
#[cfg(test)]
#[path = "高さ場/カプセルの掃引tests.rs"]
mod カプセルの掃引tests;
#[path = "高さ場/世界の地表の面def.rs"]
mod 世界の地表の面def;
#[path = "高さ場/升目の中の位置def.rs"]
mod 升目の中の位置def;
#[path = "高さ場/地表の三角形の所在def.rs"]
mod 地表の三角形の所在def;
#[cfg(test)]
#[path = "高さ場/地表の面tests.rs"]
mod 地表の面tests;
#[path = "高さ場/地表の面の問い合わせ結果def.rs"]
mod 地表の面の問い合わせ結果def;
#[path = "高さ場/地表高さの問い合わせ結果def.rs"]
mod 地表高さの問い合わせ結果def;
#[path = "高さ場/掃引したカプセルが最初に触れる地表の問い合わせ結果def.rs"]
mod 掃引したカプセルが最初に触れる地表の問い合わせ結果def;
#[path = "高さ場/格子の添字.rs"]
mod 格子の添字;
#[path = "高さ場/格子原点の座標系フレーム.rs"]
mod 格子原点の座標系フレーム;
#[path = "高さ場/線分が最初に当たる地表の問い合わせ結果def.rs"]
mod 線分が最初に当たる地表の問い合わせ結果def;
#[path = "高さ場/線分と地表の当たりdef.rs"]
mod 線分と地表の当たりdef;
#[cfg(test)]
#[path = "高さ場/線分の問い合わせtests.rs"]
mod 線分の問い合わせtests;
#[path = "高さ場/遠景地形の安定id.rs"]
mod 遠景地形の安定id;
#[cfg(test)]
#[path = "高さ場/高さ場tests.rs"]
pub(crate) mod 高さ場tests;
#[path = "高さ場/高さ場のカプセルの掃引.rs"]
mod 高さ場のカプセルの掃引;
#[path = "高さ場/高さ場の升目の四隅の供給元.rs"]
mod 高さ場の升目の四隅の供給元;
#[path = "高さ場/高さ場の地表の面の問い合わせ.rs"]
mod 高さ場の地表の面の問い合わせ;
#[path = "高さ場/高さ場の安定id.rs"]
mod 高さ場の安定id;
#[path = "高さ場/高さ場の線分の問い合わせ.rs"]
mod 高さ場の線分の問い合わせ;
#[path = "高さ場/高さ場の読み込みerrordef.rs"]
mod 高さ場の読み込みerrordef;

pub use blitz_collision::高さ場::{カプセルの掃引の問い合わせError, 升目の三角形, 升目の隅, 地表に触れた特徴, 掃引で動けた割合, 線分の問い合わせError, 線分の媒介変数};
pub use error::高さ場の生成Error;
pub use field::高さ場;
pub use reader::高さ場の読み口;
pub use specification::高さ場諸元;
pub use カプセルと地表の接触def::{カプセルと地表の接触, 掃引したカプセルが最初に触れる地表};
pub use 世界の地表の面def::世界の地表の面;
pub use 地表の三角形の所在def::地表の三角形の所在;
pub use 地表の面の問い合わせ結果def::地表の面の問い合わせ結果;
pub use 地表高さの問い合わせ結果def::地表高さの問い合わせ結果;
pub use 掃引したカプセルが最初に触れる地表の問い合わせ結果def::掃引したカプセルが最初に触れる地表の問い合わせ結果;
pub use 線分が最初に当たる地表の問い合わせ結果def::線分が最初に当たる地表の問い合わせ結果;
pub use 線分と地表の当たりdef::{線分が最初に当たる地表, 線分と地表の当たり};
pub use 遠景地形の安定id::世界の遠景地形の安定IDの文字列;
pub use 高さ場の安定id::世界の高さ場の安定IDの文字列;
pub use 高さ場の読み込みerrordef::高さ場の読み込みError;

pub use crate::asset::{try_実行時形式から高さ場を読む, try_高さ場を実行時形式へ格納する, 高さ場の実行時形式の読み書きError};
