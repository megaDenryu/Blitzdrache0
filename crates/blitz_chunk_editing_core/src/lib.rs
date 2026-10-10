//! チャンク編集の道具のコア(ネイティブ版エディターの層5のうち画面を持たない側)。
//!
//! 道具のコアとは、1つの道具について、編集ファイルの型・コマンドの型・取り消しの材料の型と、その計算を持つ層のことである。
//! 編集ファイルは、世界全体を1つのファイルにした `世界のファイル` であり、高さと地表材質を世界全体の連続した格子で持つ(モジュール `世界`)。チャンクはその範囲であり、画面は編集中のチャンクの格子点の範囲を切り出して映す。
//! 盛る・削る・平す・水平にする押し当ての列の造成のコマンド・ドラッグ中の仮の地形・取り消しとやり直し・保存(版2と、版1からの変換)を持つ。
//! 筆は押しているあいだ `ドラッグ中の仮の地形` を映して編集ファイルを変えず、離したときに押した範囲と押し当てた場所の列を持つ1つの `造成Command` を、`世界のファイルのコマンド` にして層3の `開いている編集ファイル` へ渡す。
//! 筆の計算はブラウザ版(`editor_web/src/ツール/チャンク編集/編集モデル/筆跡適用.ts`・`高さ場.ts`)に合わせる。
//!
//! 注意: このクレートは blitz_engine に依存せず、チャンク座標を自分の型で持つ。blitz_engine は blitz_render に依存し、層5のコアは描画と画面を推移的にも知らないためである。
//! 直接の依存の向きは `xtask/src/conform/dependency_whitelist/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断17」。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "押し当ての番号def.rs"]
mod 押し当ての番号def;

#[path = "筆のドラッグを確定できない理由def.rs"]
mod 筆のドラッグを確定できない理由def;

#[path = "格子点の番号def.rs"]
mod 格子点の番号def;
#[path = "造成の押し当てdef.rs"]
mod 造成の押し当てdef;
#[path = "造成の筆跡def.rs"]
mod 造成の筆跡def;

#[path = "筆の減衰def.rs"]
mod 筆の減衰def;

#[path = "チャンクの北西の角から測った水平の位置def.rs"]
mod チャンクの北西の角から測った水平の位置def;
#[path = "チャンク中心から測った水平の位置def.rs"]
mod チャンク中心から測った水平の位置def;
#[path = "チャンク座標def.rs"]
mod チャンク座標def;
#[path = "チャンク編集の変更の範囲def.rs"]
mod チャンク編集の変更の範囲def;
#[path = "ドラッグ中の仮の地形def.rs"]
mod ドラッグ中の仮の地形def;
#[path = "保存の形def.rs"]
mod 保存の形def;
#[path = "升目の中の位置def.rs"]
mod 升目の中の位置def;
#[path = "実数の床を求める計算.rs"]
mod 実数の床を求める計算;
#[path = "押した時点のファイルdef.rs"]
mod 押した時点のファイルdef;
#[path = "押し当てた場所def.rs"]
mod 押し当てた場所def;
#[path = "散布の位置の計算.rs"]
pub mod 散布の位置の計算;
#[path = "書き換えた資源の種類def.rs"]
mod 書き換えた資源の種類def;
#[path = "筆の半径def.rs"]
mod 筆の半径def;
#[path = "筆の半径を変える向きdef.rs"]
mod 筆の半径を変える向きdef;
#[cfg(test)]
#[path = "チャンク編集の道具のコアtests.rs"]
mod チャンク編集の道具のコアtests;
#[path = "道路.rs"]
pub mod 道路;
#[path = "道路の形の計算.rs"]
pub mod 道路の形の計算;
#[path = "高さのビット列def.rs"]
mod 高さのビット列def;
#[path = "高さ場def.rs"]
mod 高さ場def;
#[path = "高さ場の格子の寸法def.rs"]
mod 高さ場の格子の寸法def;

#[cfg(test)]
#[path = "ブラウザ版との照合test準備.rs"]
mod ブラウザ版との照合test準備;
#[path = "ブラウザ版と同じ数の計算.rs"]
mod ブラウザ版と同じ数の計算;
#[path = "世界.rs"]
mod 世界;
#[path = "地表材質.rs"]
pub mod 地表材質;
#[path = "建物.rs"]
mod 建物;
#[path = "散布.rs"]
mod 散布;
#[path = "見下ろし図.rs"]
pub mod 見下ろし図;
#[path = "造成.rs"]
mod 造成;

pub use チャンクの北西の角から測った水平の位置def::チャンクの北西の角から測った水平の位置;
pub use チャンク中心から測った水平の位置def::チャンク中心から測った水平の位置;
pub use チャンク座標def::チャンク座標;
pub use チャンク編集の変更の範囲def::チャンク編集の変更の範囲;
pub use ドラッグ中の仮の地形def::{ドラッグ中の仮の地形, 筆のドラッグを確定できない理由};
pub use 世界::*;
pub use 保存の形def::{世界のファイルの読み込みError, 建物の区画の読み込みError, 見下ろし図の下書きの区画の読み込みError};
pub use 建物::*;
pub use 押し当てた場所def::押し当てた場所;
pub use 押し当ての番号def::押し当ての番号;
pub use 散布::*;
pub use 書き換えた資源の種類def::書き換えた資源Kind;
pub use 筆の半径def::{筆の半径, 筆の半径の生成Error};
pub use 筆の半径を変える向きdef::筆の半径を変える向き;
pub use 造成::*;
pub use 造成の押し当てdef::造成の押し当て;
pub use 造成の筆跡def::{筆跡の失敗, 造成の筆跡};
pub use 高さのビット列def::高さのビット列;
pub use 高さ場def::{高さ場, 高さ場の生成Error};
pub use 高さ場の格子の寸法def::{高さ場の格子の寸法, 高さ場の格子の寸法の生成Error};
