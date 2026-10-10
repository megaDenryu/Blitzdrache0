//! blitz_render の公開ファサード。Vulkanの全リソースをここに集約し、生成から破棄までのライフサイクルを一元管理する。参照: CLAUDE.md「unsafe の規律」「封じ込め」。ash型は一切ここから公開しない。

#[path = "renderer/chunk_bundle.rs"]
mod chunk_bundle;
#[path = "renderer/cpu区間時間.rs"]
mod cpu区間時間;
#[path = "renderer/destroy.rs"]
mod destroy;
#[path = "renderer/draw_dispatch.rs"]
mod draw_dispatch;
#[path = "renderer/frame_dispatch_inputs.rs"]
mod frame_dispatch_inputs;
#[path = "renderer/generate.rs"]
mod generate;
#[path = "renderer/injection.rs"]
mod injection;
#[path = "renderer/presentation.rs"]
mod presentation;
#[path = "renderer/queries.rs"]
mod queries;
#[path = "renderer/reconstruct.rs"]
mod reconstruct;
#[path = "renderer/ui_dispatch.rs"]
mod ui_dispatch;
#[path = "renderer/uiテクスチャ.rs"]
mod uiテクスチャ;
#[path = "renderer/ウィンドウのハンドルの元def.rs"]
mod ウィンドウのハンドルの元def;
#[path = "renderer/シェーダーの差し替え.rs"]
mod シェーダーの差し替え;
#[path = "renderer/シェーダー定数の書き込み.rs"]
mod シェーダー定数の書き込み;
#[path = "renderer/シーンの差し替え.rs"]
mod シーンの差し替え;
#[path = "renderer/シーンの描画寸法の中間画像def.rs"]
mod シーンの描画寸法の中間画像def;
#[path = "renderer/シーン描画資源def.rs"]
mod シーン描画資源def;
#[path = "renderer/ビュー定数の書き込み.rs"]
mod ビュー定数の書き込み;
#[path = "renderer/フレーム進行def.rs"]
mod フレーム進行def;
#[path = "renderer/ベンチ計測の有効化.rs"]
mod ベンチ計測の有効化;
#[path = "renderer/レンダラーdef.rs"]
mod レンダラーdef;
#[path = "renderer/一フレームの描画.rs"]
mod 一フレームの描画;
#[path = "renderer/任意入力の材料.rs"]
mod 任意入力の材料;
#[path = "renderer/多段影定数の書き込み.rs"]
mod 多段影定数の書き込み;
#[path = "renderer/布の読み戻し.rs"]
mod 布の読み戻し;
#[path = "renderer/描画先構成def.rs"]
mod 描画先構成def;
#[path = "renderer/描画対象に付けたスキンと布def.rs"]
mod 描画対象に付けたスキンと布def;
#[path = "renderer/描画対象の書き換えの受け取り.rs"]
mod 描画対象の書き換えの受け取り;
#[path = "renderer/描画段階資源def.rs"]
mod 描画段階資源def;
#[path = "renderer/描画発行内訳def.rs"]
mod 描画発行内訳def;
#[path = "renderer/提示資源.rs"]
mod 提示資源;
#[path = "renderer/照明問い合わせの書き込み内容.rs"]
mod 照明問い合わせの書き込み内容;
#[path = "renderer/生成パス数の集計.rs"]
mod 生成パス数の集計;
#[path = "renderer/空パスの定数の書き込み.rs"]
mod 空パスの定数の書き込み;
#[path = "renderer/読み戻し画像の読み出し元.rs"]
mod 読み戻し画像の読み出し元;
#[path = "renderer/読み戻す画像の種類def.rs"]
mod 読み戻す画像の種類def;

pub use cpu区間時間::CPU区間時間;
pub use generate::{レンダラーの作り方, レンダラーの生成条件, 空中遠近合成の有無};
pub use ウィンドウのハンドルの元def::ウィンドウのハンドルの元;
use シーンの描画寸法の中間画像def::シーンの描画寸法の中間画像;
pub use レンダラーdef::レンダラー;
use 描画先構成def::描画先構成;
use 描画対象に付けたスキンと布def::{付ける資源の材料, 描画対象に付けたスキンと布};
pub use 描画発行内訳def::{パス別描画発行, 描画発行内訳, 段別個体数, 点光源の影の記録内訳, 記録側の計数};
pub use 生成パス数の集計::{大気のベイク済み画像生成パス数の記録, 間接照明生成パス数の記録};

/// レンダラーの全Vulkan破棄を1箇所で行う唯一のRAIIオーナー。破棄順は`destroy`の`破棄する`が持つ。
impl Drop for レンダラー {
    fn drop(&mut self) {
        self.破棄する();
    }
}
