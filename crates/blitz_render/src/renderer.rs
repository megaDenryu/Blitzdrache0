//! blitz_render の公開ファサード。Vulkanの全リソースをここに集約し、生成から破棄までのライフサイクルを一元管理する。参照: `.claude/規約/コード/型と誤り.md` の「unsafe の規律」。ash型は一切ここから公開しない。

#[path = "renderer/chunk_bundle.rs"]
mod chunk_bundle;
#[path = "renderer/draw_dispatch.rs"]
mod draw_dispatch;
#[path = "renderer/generate.rs"]
mod generate;
#[path = "renderer/presentation.rs"]
mod presentation;
#[path = "renderer/ウィンドウのハンドルの元def.rs"]
mod ウィンドウのハンドルの元def;
#[path = "renderer/ウインドウの描画先def.rs"]
mod ウインドウの描画先def;
#[path = "renderer/ウインドウの描画先とuidef.rs"]
mod ウインドウの描画先とuidef;
#[path = "renderer/ウインドウの描画先の表def.rs"]
mod ウインドウの描画先の表def;
#[path = "renderer/シェーダーの差し替え.rs"]
mod シェーダーの差し替え;
#[path = "renderer/シェーダー定数の書き込み.rs"]
pub(crate) mod シェーダー定数の書き込み;
#[path = "renderer/シーンの側def.rs"]
mod シーンの側def;
#[path = "renderer/シーンの側に依らない1フレームの描画.rs"]
mod シーンの側に依らない1フレームの描画;
#[path = "renderer/シーンの側へ貸す装置def.rs"]
mod シーンの側へ貸す装置def;
#[path = "renderer/シーンの描画寸法の中間画像def.rs"]
mod シーンの描画寸法の中間画像def;
#[path = "renderer/シーンを描く資源def.rs"]
mod シーンを描く資源def;
#[path = "renderer/シーン無しdef.rs"]
mod シーン無しdef;
#[path = "renderer/フレーム進行def.rs"]
pub(crate) mod フレーム進行def;
#[path = "renderer/レンダラーdef.rs"]
mod レンダラーdef;
#[path = "renderer/レンダラーの観測def.rs"]
mod レンダラーの観測def;
#[path = "renderer/一フレームの描画.rs"]
mod 一フレームの描画;
#[path = "renderer/任意入力の材料.rs"]
mod 任意入力の材料;
#[path = "renderer/借りたuiテクスチャdef.rs"]
mod 借りたuiテクスチャdef;
#[path = "renderer/借りた視点ごとの描画資源格納先def.rs"]
mod 借りた視点ごとの描画資源格納先def;
#[path = "renderer/全視点で共有する描画資源def.rs"]
mod 全視点で共有する描画資源def;
#[path = "renderer/出どころを名指したレンダラーdef.rs"]
mod 出どころを名指したレンダラーdef;
#[path = "renderer/完全な描き方で描く映し方def.rs"]
mod 完全な描き方で描く映し方def;
#[path = "renderer/持ち主ごとに貸す.rs"]
mod 持ち主ごとに貸す;
#[path = "renderer/描画の計測def.rs"]
mod 描画の計測def;
#[path = "renderer/描画先構成def.rs"]
mod 描画先構成def;
#[path = "renderer/描画対象の書き換えの受け取り.rs"]
mod 描画対象の書き換えの受け取り;
#[path = "renderer/描画束一覧def.rs"]
pub(crate) mod 描画束一覧def;
#[path = "renderer/描画段階資源def.rs"]
mod 描画段階資源def;
#[path = "renderer/描画発行内訳def.rs"]
mod 描画発行内訳def;
#[path = "renderer/提示資源.rs"]
mod 提示資源;
#[path = "renderer/検収用注入レンダラーdef.rs"]
mod 検収用注入レンダラーdef;
#[path = "renderer/検収用読み戻しレンダラーdef.rs"]
mod 検収用読み戻しレンダラーdef;
#[path = "renderer/視点ごとの描画資源def.rs"]
mod 視点ごとの描画資源def;
#[path = "renderer/視点ごとの描画資源の表def.rs"]
mod 視点ごとの描画資源の表def;
#[path = "renderer/視点ごとの描画資源格納先def.rs"]
mod 視点ごとの描画資源格納先def;
#[path = "renderer/読み戻すフレームのバッファdef.rs"]
mod 読み戻すフレームのバッファdef;
#[path = "renderer/読み戻す画像の種類def.rs"]
mod 読み戻す画像の種類def;

pub use generate::{レンダラーの作り方, レンダラーの生成条件, 空中遠近合成の有無, 簡単な描き方の有無};
pub use ウィンドウのハンドルの元def::ウィンドウのハンドルの元;
pub use ウインドウの描画先の表def::{ウインドウの描画先の番号, 借りたウインドウの描画先の表};
use シーンの描画寸法の中間画像def::シーンの描画寸法の中間画像;
pub use シーンの側def::シーンの側;
pub use シーンを描く資源def::シーンを描く資源;
pub use シーン無しdef::シーン無し;
pub use レンダラーdef::{UIだけを描くレンダラー, レンダラー};
pub use レンダラーの観測def::レンダラーの観測;
pub use 借りたuiテクスチャdef::借りたUIテクスチャ;
pub use 借りた視点ごとの描画資源格納先def::借りた視点ごとの描画資源格納先;
pub use 出どころを名指したレンダラーdef::出どころを名指したレンダラー;
pub use 描画の計測def::{CPU区間時間, 大気のベイク済み画像生成パス数の記録, 描画の計測, 暖機の状態, 間接照明生成パス数の記録};
use 描画先構成def::描画先構成;
pub use 描画束一覧def::描画束と材質の世代;
pub use 描画発行内訳def::{パス別描画発行, 描画発行内訳, 段別個体数, 点光源の影の記録内訳, 記録側の計数};
pub use 検収用注入レンダラーdef::検収用注入レンダラー;
pub use 検収用読み戻しレンダラーdef::検収用読み戻しレンダラー;
pub use 視点ごとの描画資源の表def::{描き方ごとの視点の数, 残しておく3Dの絵を持つ視点の番号, 視点ごとの描画資源の作り方, 視点ごとの描画資源の番号};
pub use 読み戻す画像の種類def::{今のフレームの色の読み戻し, 動きベクトルの読み戻し, 圧縮前のHDRの読み戻し, 局所可視度の読み戻し, 最終深度の読み戻し, 読み戻す画像の種類};
