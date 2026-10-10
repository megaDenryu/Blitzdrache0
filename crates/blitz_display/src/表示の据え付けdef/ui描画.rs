//! UIの入力とUI描画データへの変換。eguiとwinitの統合を持ち、ウィンドウから入力を取り出し、OSへの出力を反映する。UIテクスチャの更新をレンダラーへ反映するのは表示の据え付けである。
//! 変換器(`ui描画の変換器の定義`)自体はウィンドウにもGPUにも触らない。

#[path = "ui描画/uiテクスチャの更新def.rs"]
mod uiテクスチャの更新def;
#[cfg(test)]
#[path = "ui描画/ui描画の変換のテクスチャの更新tests.rs"]
mod ui描画の変換のテクスチャの更新tests;
#[path = "ui描画/ui描画の変換の成果def.rs"]
mod ui描画の変換の成果def;
#[path = "ui描画/ui描画の変換器def.rs"]
mod ui描画の変換器def;
#[path = "ui描画/テクスチャの補間の変換.rs"]
mod テクスチャの補間の変換;
#[path = "ui描画/テクスチャミラーdef.rs"]
mod テクスチャミラーdef;
#[path = "ui描画/テクスチャ識別子の変換.rs"]
mod テクスチャ識別子の変換;
#[path = "ui描画/図形一覧の描画データへの変換.rs"]
mod 図形一覧の描画データへの変換;
#[path = "ui描画/点あたり画素数def.rs"]
mod 点あたり画素数def;
#[path = "ui描画/物理画素の実数def.rs"]
mod 物理画素の実数def;
#[path = "ui描画/画像の部分更新def.rs"]
mod 画像の部分更新def;
#[cfg(test)]
#[path = "ui描画/画面の応答tests.rs"]
mod 画面の応答tests;
#[path = "ui描画/論理座標の実数def.rs"]
mod 論理座標の実数def;
#[path = "ui描画/論理座標の矩形def.rs"]
mod 論理座標の矩形def;

pub use uiテクスチャの更新def::UIテクスチャの更新;
pub use ui描画の変換の成果def::UI描画の変換の成果;
pub use ui描画の変換器def::{UIへ描く画面, UI描画の変換器};
pub use 点あたり画素数def::点あたり画素数;
pub use 物理画素の実数def::物理画素の実数;
use 論理座標の実数def::論理座標の実数;
pub use 論理座標の矩形def::{論理座標の矩形, 論理座標の矩形Error};

use std::sync::Arc;
use winit::event::WindowEvent;
use winit::window::Window;

use super::{UIイベントの応答, UI入力の扱い, 画面の描画Error};

// UIの入力と変換は、egui-winitが入力とOSへの出力に使うウィンドウの複製を保持する。UIテクスチャの更新をレンダラーへ反映するのは、レンダラーを持つ表示の据え付けである。
pub(super) struct UI描画の入力と変換 {
    変換器: UI描画の変換器,
    winit統合: egui_winit::State,
    ウィンドウ: Arc<Window>,
}

impl UI描画の入力と変換 {
    pub(super) fn new(ウィンドウ: Arc<Window>) -> Self {
        let コンテキスト = egui::Context::default();
        let 初期の点あたり画素数 = egui_winit::pixels_per_point(&コンテキスト, &ウィンドウ);
        let winit統合 = egui_winit::State::new(コンテキスト.clone(), egui::ViewportId::ROOT, ウィンドウ.as_ref(), Some(初期の点あたり画素数), ウィンドウ.theme(), None);
        Self {
            変換器: UI描画の変換器::new(コンテキスト),
            winit統合,
            ウィンドウ,
        }
    }

    pub(super) fn eguiの本体(&self) -> &egui::Context {
        self.winit統合.egui_ctx()
    }

    pub(super) fn uiへイベントを渡す(&mut self, event: &WindowEvent, 扱い: UI入力の扱い) -> UIイベントの応答 {
        match 扱い {
            UI入力の扱い::渡す => UIイベントの応答::from_eguiの応答(self.winit統合.on_window_event(&self.ウィンドウ, event)),
            UI入力の扱い::渡さない => UIイベントの応答::渡さなかった(),
        }
    }

    // winitの入力を取り出して画面を描き、OSへの出力をウィンドウへ反映して、GPUへ反映する前の成果を返す。
    pub(super) fn try_画面を描いて変換する<画面: UIへ描く画面 + ?Sized>(&mut self, 画面: &mut 画面) -> Result<UI描画の変換の成果<画面::操作>, 画面の描画Error<画面::操作>> {
        let 入力 = self.winit統合.take_egui_input(&self.ウィンドウ);
        let mut 成果 = self.変換器.try_画面を描いて変換する(画面, 入力)?;
        self.winit統合.handle_platform_output(&self.ウィンドウ, 成果.osへの出力を引き取る());
        Ok(成果)
    }
}
