//! @contract ベイクと変換はゲームと同じ関数を呼び、自前で書き直さない。ゲームと同じ絵になる保証を崩さないためである(判断15)。
//! @coupled 道具のコアは描画を知らない。描画のクレート(blitz_render)への依存は、道具の画面(このクレートとモデル編集の画面 `blitz_model_editing_view`)と、道具の画面が共有する描画束の登録の部品(`blitz_editor_draw_bundle`)と、層6(エディターの実行ファイル)が持つ。直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! @see `_doc/設計/ネイティブ版エディター基盤.md`「層と依存の向き」「判断15」「判断18」。

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "エンジンのチャンクの値へ写す.rs"]
mod エンジンのチャンクの値へ写す;
#[path = "ギズモ.rs"]
mod ギズモ;
#[path = "シーンビューの投影def.rs"]
mod シーンビューの投影def;
#[path = "チャンク編集のパネルdef.rs"]
mod チャンク編集のパネルdef;
#[path = "チャンク編集のパネルが求める操作def.rs"]
mod チャンク編集のパネルが求める操作def;
#[path = "チャンク編集のパネルが求める操作の変換error.rs"]
mod チャンク編集のパネルが求める操作の変換error;
#[path = "チャンク編集のパネルの変更def.rs"]
mod チャンク編集のパネルの変更def;
#[path = "ドラッグ中の仮の状態def.rs"]
mod ドラッグ中の仮の状態def;
#[path = "ブラシkind.rs"]
mod ブラシkind;
#[path = "ブラシのドラッグdef.rs"]
mod ブラシのドラッグdef;
#[path = "ブラシの強さdef.rs"]
mod ブラシの強さdef;
#[path = "ブラシの操作の状態def.rs"]
mod ブラシの操作の状態def;
#[path = "ブラシの範囲の輪def.rs"]
mod ブラシの範囲の輪def;
#[path = "ブラシの設定def.rs"]
mod ブラシの設定def;
#[path = "ブラシの道具の名乗りdef.rs"]
mod ブラシの道具の名乗りdef;
#[path = "世界のパネルdef.rs"]
mod 世界のパネルdef;
#[path = "世界の木のゲームオブジェクトへの操作def.rs"]
mod 世界の木のゲームオブジェクトへの操作def;
#[path = "世界の木へ置くインスタンスdef.rs"]
mod 世界の木へ置くインスタンスdef;
#[path = "世界の木へ置く位置の計算error.rs"]
mod 世界の木へ置く位置の計算error;
#[path = "使っているブラシdef.rs"]
mod 使っているブラシdef;
#[path = "光線と形の交差.rs"]
pub mod 光線と形の交差;
#[path = "動物の編集.rs"]
mod 動物の編集;
#[path = "地形の表示def.rs"]
mod 地形の表示def;
#[path = "地面の三角形def.rs"]
mod 地面の三角形def;
#[path = "地面の上の点def.rs"]
mod 地面の上の点def;
#[path = "建物と散布.rs"]
mod 建物と散布;
#[path = "映している地面の三角形def.rs"]
mod 映している地面の三角形def;
#[path = "映し直すチャンクdef.rs"]
mod 映し直すチャンクdef;
#[path = "映すチャンクの集まりdef.rs"]
mod 映すチャンクの集まりdef;
#[path = "材質のブラシの設定def.rs"]
mod 材質のブラシの設定def;
#[path = "焼き直した地面の頂点def.rs"]
mod 焼き直した地面の頂点def;
#[path = "焼く対象のチャンクdef.rs"]
mod 焼く対象のチャンクdef;
#[path = "画面の面の向きdef.rs"]
mod 画面の面の向きdef;
#[path = "箱の8つの角def.rs"]
mod 箱の8つの角def;
#[path = "見た目で描いた配置情報def.rs"]
mod 見た目で描いた配置情報def;
#[path = "見下ろし図の編集.rs"]
pub mod 見下ろし図の編集;
#[path = "識別色の地表の材質def.rs"]
mod 識別色の地表の材質def;
#[path = "道路の編集.rs"]
pub mod 道路の編集;
#[path = "選んだものへ寄せる先def.rs"]
mod 選んだものへ寄せる先def;
#[path = "選択の道具の名乗りdef.rs"]
mod 選択の道具の名乗りdef;
#[path = "配置情報の一覧とインスペクター.rs"]
mod 配置情報の一覧とインスペクター;
#[path = "配置情報の描き分けdef.rs"]
mod 配置情報の描き分けdef;
#[path = "配置情報の欄の変更def.rs"]
mod 配置情報の欄の変更def;
#[path = "配置情報の箱def.rs"]
mod 配置情報の箱def;
#[path = "配置情報の箱list.rs"]
mod 配置情報の箱list;
#[path = "配置情報の表示def.rs"]
mod 配置情報の表示def;
#[path = "配置情報の表示の組def.rs"]
mod 配置情報の表示の組def;
#[path = "重ね描きの集め先def.rs"]
mod 重ね描きの集め先def;
#[path = "頂点を焼き直すチャンクdef.rs"]
mod 頂点を焼き直すチャンクdef;

use blitz_editor_view::{シーンビューの中の画素の位置, 世界の点の投影結果, 倍精度の位置, 倍精度の向き, 倍精度の変位, 視線の光線};

pub use エンジンのチャンクの値へ写す::{toエンジンのチャンク一辺, toエンジンのチャンク座標};
pub use ギズモ::{ギズモで回せる回転, ギズモで変えられる大きさ, ギズモで操作できる選んでいる配置情報のTransform, 配置情報のTransformへ当てられるギズモの操作量};
pub use シーンビューの投影def::シーンビューの投影;
pub use チャンク編集のパネルdef::{チャンク編集のパネル, 選んでいる世界の物, 選択対象パネル};
pub use チャンク編集のパネルが求める操作def::チャンク編集のパネルが求める操作;
pub use チャンク編集のパネルが求める操作の変換error::チャンク編集のパネルが求める操作の変換Error;
pub use チャンク編集のパネルの変更def::チャンク編集のパネルの変更;
pub use ドラッグ中の仮の状態def::ドラッグ中の仮の状態;
pub use ブラシkind::{シフトキーの状態, ブラシKind};
pub use ブラシのドラッグdef::{ブラシのドラッグ, 描く前の押し当て};
pub use ブラシの強さdef::ブラシの強さ;
pub use ブラシの操作の状態def::ブラシの操作の状態;
pub use ブラシの範囲の輪def::ブラシの範囲の輪;
pub use ブラシの設定def::{ブラシの設定, ブラシの設定の変更};
pub use ブラシの道具の名乗りdef::{地表ペイントの名乗り, 造成の名乗り};
pub use 世界のパネルdef::世界のパネル;
pub use 世界の木のゲームオブジェクトへの操作def::世界の木のゲームオブジェクトへの操作;
pub use 世界の木へ置くインスタンスdef::{世界の木へ置くインスタンス, 世界の木へ置く位置の決め方};
pub use 世界の木へ置く位置の計算error::世界の木へ置く位置の計算Error;
pub use 使っているブラシdef::使っているブラシ;
pub use 動物の編集::*;
pub use 地形の表示def::地形の表示;
pub use 地面の三角形def::地面の三角形;
pub use 地面の上の点def::地面の上の点;
pub use 建物と散布::*;
pub use 映している地面の三角形def::映している地面の三角形;
pub use 映し直すチャンクdef::映し直すチャンク;
pub use 映すチャンクの集まりdef::映すチャンクの集まり;
pub use 材質のブラシの設定def::{材質のブラシの設定, 材質のブラシの設定の変更};
pub use 焼き直した地面の頂点def::焼き直した地面の頂点;
pub use 焼く対象のチャンクdef::{地面の表示Error, 焼いた地面, 焼く対象のチャンク};
pub use 画面の面の向きdef::画面の面の向き;
pub use 箱の8つの角def::{箱の8つの角, 箱の縁取り, 箱の面, 箱の面の色};
pub use 見た目で描いた配置情報def::{箱の面の更新, 見た目で描いた配置情報};
pub use 選んだものへ寄せる先def::{寄せる距離, 寄せる距離の生成Error, 選んだものへ寄せる先};
pub use 選択の道具の名乗りdef::選択の名乗り;
pub use 配置情報の一覧とインスペクター::*;
pub use 配置情報の描き分けdef::{仮のtransformの物, 配置情報の描き分け};
pub use 配置情報の欄の変更def::配置情報の欄の変更;
pub use 配置情報の箱def::配置情報の箱;
pub use 配置情報の箱list::配置情報の箱List;
pub use 配置情報の表示def::{表示を持つ識別子, 配置情報の表示};
pub use 配置情報の表示の組def::配置情報の表示の組;
pub use 重ね描きの集め先def::重ね描きの集め先;
pub use 頂点を焼き直すチャンクdef::頂点を焼き直すチャンク;
