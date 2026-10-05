//! UIの入力とUI描画データへの変換。eguiとwinitの統合を持ち、ウインドウから入力を取り出し、OSへの出力とUIテクスチャの更新を反映する。
//! 変換器(`ui描画の変換器の定義`)自体はウインドウにもGPUにも触らない。

#[path = "ui描画/mesh_convert.rs"]
mod mesh_convert;
#[path = "ui描画/scissor_convert.rs"]
mod scissor_convert;
#[path = "ui描画/texture_id_map.rs"]
mod texture_id_map;
#[path = "ui描画/texture_mirror.rs"]
mod texture_mirror;
#[path = "ui描画/texture_sync.rs"]
mod texture_sync;
#[cfg(test)]
#[path = "ui描画/ui描画の変換の基準値の試験.rs"]
mod ui描画の変換の基準値の試験;
#[path = "ui描画/ui描画の変換器の定義.rs"]
pub(crate) mod ui描画の変換器の定義;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "ui描画/ui描画の試験の共通.rs"]
pub(crate) mod ui描画の試験の共通;

pub use ui描画の変換器の定義::UIへ描く画面;

use winit::event::WindowEvent;
use winit::window::Window;

use super::{UIの描画成果, UIイベントの応答, UI入力の扱い, 再描画の要求, 表示の据え付けエラー};
use texture_sync::UIテクスチャの更新;
use ui描画の変換器の定義::UI描画の変換器;

// 1つのウインドウのegui-winitの状態と変換器の組。ウインドウとレンダラーは持ち主の表示の据え付けが持ち、呼ぶたびに貸す。
pub(super) struct UI描画の入力と変換 {
    変換器: UI描画の変換器,
    winit統合: egui_winit::State,
}

impl UI描画の入力と変換 {
    pub(super) fn 生成する(window: &Window) -> Self {
        let コンテキスト = egui::Context::default();
        let 初期ppp = egui_winit::pixels_per_point(&コンテキスト, window);
        let winit統合 = egui_winit::State::new(コンテキスト.clone(), egui::ViewportId::ROOT, window, Some(初期ppp), window.theme(), None);
        Self {
            変換器: UI描画の変換器::生成する(コンテキスト),
            winit統合,
        }
    }

    pub(super) fn eguiの本体を見る(&self) -> &egui::Context {
        self.変換器.eguiの本体を見る()
    }

    pub(super) fn uiへイベントを渡す(&mut self, window: &Window, event: &WindowEvent, 扱い: UI入力の扱い) -> UIイベントの応答 {
        match 扱い {
            UI入力の扱い::渡す => UIイベントの応答::eguiの応答から作る(self.winit統合.on_window_event(window, event)),
            UI入力の扱い::渡さない => UIイベントの応答::渡さなかった(),
        }
    }

    // 画面が無い指定では、winitの入力を取り出さず、eguiを1度も実行しない(判断34)。この判定は入力を取り出す前に行う。
    pub(super) fn ui描画データを作る(&mut self, window: &Window, レンダラー: &mut blitz_render::レンダラー, 画面: Option<&mut dyn UIへ描く画面>) -> Result<UIの描画成果, 表示の据え付けエラー> {
        let Some(画面) = 画面 else {
            return Ok(UIの描画成果::生成する(None, 再描画の要求::要求なし));
        };
        let 入力 = self.winit統合.take_egui_input(window);
        let 成果 = self.変換器.画面を描いて変換する(画面, 入力)?;
        self.winit統合.handle_platform_output(window, 成果.osへの出力);
        for 更新 in 成果.テクスチャの更新一覧 {
            テクスチャの更新をレンダラーへ反映する(更新, レンダラー)?;
        }
        Ok(UIの描画成果::生成する(Some(成果.ui描画データ), 再描画の要求::eguiの待ち時間から作る(成果.再描画までの待ち時間)))
    }
}

// 変換器はGPUに触らないため、変換器が作った更新の列をレンダラーへ反映するのはこの呼び出し側だけである。
fn テクスチャの更新をレンダラーへ反映する(更新: UIテクスチャの更新, レンダラー: &mut blitz_render::レンダラー) -> Result<(), blitz_render::レンダラーエラー> {
    match 更新 {
        UIテクスチャの更新::登録(識別子, 素材) => レンダラー.uiテクスチャを登録する(識別子, 素材),
        UIテクスチャの更新::削除(識別子) => {
            レンダラー.uiテクスチャを削除する(識別子);
            Ok(())
        }
    }
}
