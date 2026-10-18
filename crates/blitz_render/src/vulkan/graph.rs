//! レンダーグラフ中核: 仮想リソース・用途・パス宣言・バリア導出・実行器。
//! 波1でシーン描画・読み戻しコピー・提示への配置切り替えをこの上へ移行する
//! （外部から見える公開APIは変わらない。ここはblitz_render内部の機構）。
//! 波2でバッファ対応(コンピュートパス・GPU粒子トイ)を追加する。
//! 参照: `_doc/設計/レンダーグラフ.md`。

#[path = "graph/aspect.rs"]
mod aspect;
#[path = "graph/builder.rs"]
mod builder;
#[path = "graph/context.rs"]
mod context;
#[path = "graph/depth_attachment.rs"]
mod depth_attachment;
#[path = "graph/executor.rs"]
mod executor;
#[path = "graph/handle.rs"]
mod handle;
#[path = "graph/pass.rs"]
mod pass;
#[path = "graph/registry.rs"]
mod registry;
#[path = "graph/state.rs"]
mod state;
#[path = "graph/usage.rs"]
mod usage;
#[path = "graph/カラー添付列def.rs"]
mod カラー添付列def;
#[path = "graph/クリア指定def.rs"]
mod クリア指定def;
#[path = "graph/バッファの登録簿.rs"]
mod バッファの登録簿;
#[path = "graph/バッファバリアの導出.rs"]
pub(crate) mod バッファバリアの導出;
#[path = "graph/バッファ状態.rs"]
pub(crate) mod バッファ状態;
#[path = "graph/バッファ用途列.rs"]
mod バッファ用途列;
#[path = "graph/バリアの導出.rs"]
pub(crate) mod バリアの導出;
#[path = "graph/バリア発行器.rs"]
mod バリア発行器;
#[path = "graph/パスの区切りdef.rs"]
mod パスの区切りdef;
#[path = "graph/パスの名前listdef.rs"]
mod パスの名前listdef;
#[path = "graph/パスリソース使用.rs"]
pub(crate) mod パスリソース使用;
#[path = "graph/初期状態.rs"]
mod 初期状態;
#[path = "graph/動的レンダリング.rs"]
mod 動的レンダリング;

pub(crate) use aspect::画像アスペクト;
pub(crate) use builder::グラフ;
pub(crate) use context::GPU命令の積み先と宣言済み資源の取り出し口;
pub(crate) use depth_attachment::深度アタッチメント;
pub(crate) use executor::グラフ実行器;
pub(crate) use handle::{バッファハンドル, 画像ハンドル};
pub(crate) use pass::{パス宣言, パス種別};
pub(crate) use state::画像状態;
pub(crate) use usage::{バッファ用途, 画像用途};
pub(crate) use カラー添付列def::カラー添付列;
pub(crate) use クリア指定def::クリア指定;
#[cfg(test)]
pub(crate) use バリアの導出::{バリアを導出する, 地点別バリア, 画像バリア記述, 配置切り替え位置};
#[cfg(test)]
pub(crate) use パスの区切りdef::パスの区切り;
pub(crate) use パスの区切りdef::区切りを持つパスの名前;
pub use パスの名前listdef::パスの名前List;
pub(crate) use 初期状態::{
    uiテクスチャの画素段読み直後状態, 前フレームhdr中間画像読み直後状態, 前フレームコンピュート読み直後状態, 前フレームシャドウマップ読み直後状態, 前フレーム今のフレームの色読み直後状態, 前フレーム動きベクトル書き込み直後状態,
    前フレーム深度書き込み直後状態, 前フレーム画素段読み直後状態, 前フレーム粒子読み直後状態, 前フレーム頂点入力読み直後状態, 取得直後の色画像状態, 局所可視度の画像の前フレーム直後状態, 履歴画像の前フレーム直後状態,
    材質テクスチャの画素段読み直後状態, 残しておく3dの絵の深度の前フレーム直後状態, 残しておく3dの絵の色の前フレーム直後状態, 焼いた画像を参照するだけのときの初期状態, 焼いた画像を焼き直すときの初期状態, 直前の送信でコンピュート書き直後状態,
};
