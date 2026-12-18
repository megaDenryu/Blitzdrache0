//! @explain @contract @purpose @coupled @see チャンク編集の道具のコア(ネイティブ版エディターの層5のうち画面を持たない側)。
//!
//! 道具のコアとは、1つの道具について、編集ファイルの型・コマンドの型・取り消しの材料の型と、その計算を持つ層のことである。
//! 編集ファイルは、世界全体を1つのファイルにした `世界のファイル` であり、高さと地表材質を世界全体の連続した格子で持つ(モジュール `世界`)。チャンクはその範囲であり、画面は編集中のチャンクの格子点の範囲を切り出して映す。
//! 盛る・削る・平す・水平にする押し当ての列の造成Command・ドラッグ中の仮の地形・取り消しとやり直し・保存を持つ。
//! ブラシは押しているあいだ `ドラッグ中の仮の地形` を映して編集ファイルを変えず、離したときに押した範囲と押し当てた場所の列を持つ1つの `造成Command` を、`世界のファイルCommand` にして層3の `開いている編集ファイル` へ渡す。
//! ブラシの計算はブラウザ版(`editor_web/src/ツール/チャンク編集/編集モデル/筆跡適用.ts`・`高さ場.ts`)に合わせる。
//!
//! 注意: このクレートは blitz_engine に依存せず、チャンク座標を自分の型で持つ。blitz_engine は blitz_render に依存し、層5のコアは描画と画面を推移的にも知らないためである。
//! 直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断17」。

#![forbid(unsafe_code)]

#[path = "配布する見た目の一式def.rs"]
mod 配布する見た目の一式def;
pub use 配布する見た目の一式def::{見た目の書き出し先, 配布する見た目のreadError, 配布する見た目の一式};

#[path = "押し当ての番号def.rs"]
mod 押し当ての番号def;

#[path = "ブラシのドラッグの確定error.rs"]
mod ブラシのドラッグの確定error;

#[path = "格子点の番号def.rs"]
mod 格子点の番号def;
#[path = "造成のストロークdef.rs"]
mod 造成のストロークdef;
#[path = "造成の押し当てdef.rs"]
mod 造成の押し当てdef;

#[path = "ブラシの減衰def.rs"]
mod ブラシの減衰def;

#[path = "チャンクの北西の角から測った水平の位置def.rs"]
mod チャンクの北西の角から測った水平の位置def;
#[path = "チャンク中心から測った水平の位置def.rs"]
mod チャンク中心から測った水平の位置def;
#[path = "チャンク座標def.rs"]
mod チャンク座標def;
#[path = "チャンク編集の変更の範囲def.rs"]
mod チャンク編集の変更の範囲def;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "ドラッグ中の仮の地形def.rs"]
mod ドラッグ中の仮の地形def;
#[path = "ブラシの半径def.rs"]
mod ブラシの半径def;
#[path = "ブラシの半径を変える向きdef.rs"]
mod ブラシの半径を変える向きdef;
#[path = "保存の形def.rs"]
mod 保存の形def;
#[path = "升目の中の位置def.rs"]
mod 升目の中の位置def;
#[path = "実数の切り捨ての計算.rs"]
mod 実数の切り捨ての計算;
#[path = "押した時点のファイルdef.rs"]
mod 押した時点のファイルdef;
#[path = "押し当てた場所def.rs"]
mod 押し当てた場所def;
#[path = "散布の位置の計算.rs"]
pub mod 散布の位置の計算;
#[path = "書き換えた資源kind.rs"]
mod 書き換えた資源kind;
#[path = "道路.rs"]
pub mod 道路;
#[path = "道路の形の計算.rs"]
pub mod 道路の形の計算;
#[path = "配置情報.rs"]
pub mod 配置情報;
#[path = "高さのビット列def.rs"]
mod 高さのビット列def;
#[path = "高さ場def.rs"]
mod 高さ場def;
#[path = "高さ場の格子の寸法def.rs"]
mod 高さ場の格子の寸法def;

#[path = "ブラウザ版と同じ数値計算.rs"]
mod ブラウザ版と同じ数値計算;
#[path = "世界.rs"]
mod 世界;
#[path = "世界の木とコマンド.rs"]
mod 世界の木とコマンド;
#[path = "動物.rs"]
mod 動物;
#[path = "地表材質.rs"]
pub mod 地表材質;
#[path = "建物.rs"]
mod 建物;
#[path = "散布.rs"]
mod 散布;
#[path = "見た目のプレハブの識別子.rs"]
mod 見た目のプレハブの識別子;
#[path = "見下ろし図.rs"]
pub mod 見下ろし図;
#[path = "造成.rs"]
mod 造成;

use blitz_editor_core::座標軸;

pub use チャンクの北西の角から測った水平の位置def::チャンクの北西の角から測った水平の位置;
pub use チャンク中心から測った水平の位置def::チャンク中心から測った水平の位置;
pub use チャンク座標def::チャンク座標;
pub use チャンク編集の変更の範囲def::チャンク編集の変更の範囲;
pub use ドラッグ中の仮の地形def::{ドラッグ中の仮の地形, ブラシのドラッグの確定Error};
pub use ブラシの半径def::{ブラシの半径, ブラシの半径の生成Error};
pub use ブラシの半径を変える向きdef::ブラシの半径を変える向き;
pub use 世界::*;
pub use 世界の木とコマンド::*;
pub use 保存の形def::{世界のファイルのreadError, 世界の木の区画のreadError, 動物の区画のreadError, 建物の区画のreadError, 見下ろし図の下書きの区画のreadError};
pub use 動物::*;
pub use 建物::*;
pub use 押し当てた場所def::押し当てた場所;
pub use 押し当ての番号def::押し当ての番号;
pub use 散布::*;
pub use 書き換えた資源kind::書き換えた資源Kind;
pub use 造成::*;
pub use 造成のストロークdef::{造成のストローク, 造成のストロークの生成Error};
pub use 造成の押し当てdef::造成の押し当て;
pub use 配置情報::{
    三次元の回転, 共有される配置情報の一覧の行List, 固有の欄なし, 大きさなし, 画面に出す名前, 縦の軸まわりの回転, 軸ごとの大きさ, 選んでいる配置情報, 選んでいる配置情報のTransform, 配置情報のTransform, 配置情報のコマンドの生成Error,
    配置情報の一覧の行, 配置情報の一覧の行List, 配置情報の値の生成Error, 配置情報の回転, 配置情報の固有の欄, 配置情報の大きさ, 配置情報の既定の欄, 配置情報の欄, 配置情報の欄の適用Error, 配置情報の種類の表示名, 配置情報格納先,
    配置情報格納先の共通手順,
};
pub use 高さのビット列def::高さのビット列;
pub use 高さ場def::{高さ場, 高さ場の生成Error};
pub use 高さ場の格子の寸法def::{高さ場の格子の寸法, 高さ場の格子の寸法の生成Error};
