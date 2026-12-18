//! @explain @purpose 1フレームの命令を積む工程・送信・提示。dynamic rendering + synchronization2で行う。
//! 命令を積むのを頼む側がデバイスとキューとコマンドバッファを運ばずに済むよう、局面はセッション型のメソッドとして開ける
//! (積み始めは`environment`と`session`、積むのは`record`、閉じて送信し提示するのは`送信と提示`)。

#[path = "frame/copy.rs"]
mod copy;
#[path = "frame/dispatch.rs"]
mod dispatch;
#[path = "frame/environment.rs"]
mod environment;
#[path = "frame/images.rs"]
mod images;
#[path = "frame/present.rs"]
mod present;
#[path = "frame/record.rs"]
pub(crate) mod record;
#[path = "frame/record_counts.rs"]
mod record_counts;
#[path = "frame/record_metrics.rs"]
mod record_metrics;
#[path = "frame/session.rs"]
mod session;
#[path = "frame/types.rs"]
mod types;
#[path = "frame/uiの型.rs"]
mod uiの型;
#[path = "frame/ジオメトリの描画発行def.rs"]
mod ジオメトリの描画発行def;
#[path = "frame/セット別束縛計数def.rs"]
mod セット別束縛計数def;
#[path = "frame/フレームで共有するベイクの入力def.rs"]
pub(crate) mod フレームで共有するベイクの入力def;
#[path = "frame/共有セットの束縛.rs"]
mod 共有セットの束縛;
#[path = "frame/布描画の型.rs"]
mod 布描画の型;
#[path = "frame/影の型.rs"]
mod 影の型;
#[path = "frame/後処理の型.rs"]
mod 後処理の型;
#[path = "frame/描画の切り替えの集計.rs"]
mod 描画の切り替えの集計;
#[path = "frame/点光源の影の型.rs"]
mod 点光源の影の型;
#[path = "frame/点光源の影の集計.rs"]
mod 点光源の影の集計;
#[path = "frame/空の型.rs"]
mod 空の型;
#[path = "frame/送信と提示.rs"]
mod 送信と提示;
#[path = "frame/送信と提示の材料def.rs"]
mod 送信と提示の材料def;
#[path = "frame/送信後の結末def.rs"]
mod 送信後の結末def;

#[path = "frame/acquire.rs"]
mod acquire;
#[path = "frame/depth_prepass_draw.rs"]
pub(crate) mod depth_prepass_draw;
#[path = "frame/描画コマンド.rs"]
pub(crate) mod 描画コマンド;

pub(crate) use crate::vulkan::descriptor::共有セット束縛;
pub(crate) use acquire::取得結果;
pub(crate) use dispatch::{任意描画入力, 描画対象入力};
pub(crate) use environment::フレームのGPU命令を積む実行環境;
pub(crate) use images::{HDR中間画像と光のにじみ画像, フレームへ貸す中間画像, フレーム画像の組, 光のにじみ画像, 画像とビュー};
pub(crate) use record::{
    UIだけのフレームの命令を積む材料, ウインドウに置いた視点の命令を積む材料, ウインドウの命令を積む材料, フレームの命令を積む材料, 残しておいた絵の複写の材料, 視点の命令を積む材料, 記録の実績
};
pub use record_counts::積む側の計数;
pub(crate) use record_metrics::記録の計器;
pub(crate) use session::フレームのGPU命令を積むコマンドバッファ;
pub(crate) use types::{ジオメトリ入力, スキニング描画入力, 描画方式, 粒子描画入力};
pub(crate) use uiの型::{UIメッシュのバッファの束縛, UIメッシュの読み込み元バッファ, UI描画入力, UI描画項目};
pub(crate) use ジオメトリの描画発行def::ジオメトリの描画発行;
pub(crate) use セット別束縛計数def::{セット別束縛計数, セット番号の数};
pub(crate) use 布描画の型::{
    布のシミュレーションのバッファ, 布のシミュレーションの入力, 布のメッシュの描画入力, 布の工程のパイプライン, 布の工程の規模, 布シャドウ描画入力, 布描画の外部資源, 布描画入力
};
pub(crate) use 影の型::{シャドウ描画入力, 距離区分別のシャドウ入力};
pub(crate) use 後処理の型::{光のにじみ描画入力, 明るさの圧縮描画入力};
pub(crate) use 描画の切り替えの集計::積む側切替計数;
pub(crate) use 点光源の影の型::{灯を原点にした描画発行の位置, 点光源の影の描画発行, 点光源の影の束縛};
pub(crate) use 空の型::{空中遠近合成描画入力, 空描画入力};
pub(crate) use 送信と提示の材料def::{提示する画像, 送信と提示の材料};
pub(crate) use 送信後の結末def::送信後の結末;
