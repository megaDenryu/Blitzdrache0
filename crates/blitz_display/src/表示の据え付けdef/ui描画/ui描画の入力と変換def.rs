//! UI描画の入力と変換: メインのウインドウの egui-winit の状態と、egui へ渡すメインのウインドウの位置と大きさの情報と、UI描画の変換器を持ち、メインのウインドウの出来事を egui の入力へ書き留め、全部のビューポートの情報を入れた入力で画面を描いて変換する型。
//! メインでないビューポートの入れ子の実行は画面の描画の途中で起きるため、その実行が出したテクスチャの差分は、メインのウインドウの実行の差分より先に変換する。

use super::{UIへ描く画面, UIを描いた範囲, UIイベントの応答, UI入力の扱い, UI描画の変換の成果, UI描画の変換器, 点あたり画素数};
use blitz_render::ウィンドウ寸法;
use std::cell::RefCell;
use std::sync::Arc;
use winit::event::WindowEvent;
use winit::window::Window;

use super::super::メインでないウインドウ::{メインでないビューポートの表, 入れ子の描画の図形, 表の始めを知らせる画面};
use super::super::画面の描画Error;

// UIの入力と変換は、egui-winitが入力とOSへの出力に使うメインのウインドウの複製と、egui へ渡すメインのウインドウの位置と大きさの情報と、直近の実行がメインのウインドウにUIを描いた範囲を保持する。UIテクスチャの更新をレンダラーへ反映するのは、レンダラーを持つ表示の据え付けである。
pub(in crate::表示の据え付けdef) struct UI描画の入力と変換 {
    変換器: UI描画の変換器,
    winit統合: egui_winit::State,
    ウィンドウ: Arc<Window>,
    メインの情報: egui::ViewportInfo,
    直近のuiを描いた範囲: UIを描いた範囲,
}

impl UI描画の入力と変換 {
    pub(in crate::表示の据え付けdef) fn new(ウィンドウ: Arc<Window>) -> Self {
        let コンテキスト = egui::Context::default();
        let 初期の点あたり画素数 = egui_winit::pixels_per_point(&コンテキスト, &ウィンドウ);
        let winit統合 = egui_winit::State::new(コンテキスト.clone(), egui::ViewportId::ROOT, ウィンドウ.as_ref(), Some(初期の点あたり画素数), ウィンドウ.theme(), None);
        let mut メインの情報 = egui::ViewportInfo::default();
        egui_winit::update_viewport_info(&mut メインの情報, &コンテキスト, &ウィンドウ, true);
        Self {
            変換器: UI描画の変換器::new(コンテキスト),
            winit統合,
            ウィンドウ,
            メインの情報,
            直近のuiを描いた範囲: UIを描いた範囲::default(),
        }
    }

    pub(in crate::表示の据え付けdef) fn ウィンドウ(&self) -> &Arc<Window> {
        &self.ウィンドウ
    }

    pub(in crate::表示の据え付けdef) fn 直近のuiを描いた範囲(&self) -> &UIを描いた範囲 {
        &self.直近のuiを描いた範囲
    }

    pub(in crate::表示の据え付けdef) fn eguiの本体(&self) -> &egui::Context {
        self.winit統合.egui_ctx()
    }

    pub(in crate::表示の据え付けdef) fn uiへイベントを渡す(&mut self, event: &WindowEvent, 扱い: UI入力の扱い) -> UIイベントの応答 {
        match 扱い {
            UI入力の扱い::渡す => UIイベントの応答::from_eguiの応答(self.winit統合.on_window_event(&self.ウィンドウ, event)),
            UI入力の扱い::渡さない => UIイベントの応答::渡さなかった(),
        }
    }

    // winitの入力を取り出し、全部のビューポートの位置と大きさの情報を入れて画面を描き、OSへの出力をウィンドウへ反映し、メインのウインドウにUIを描いた範囲を書き留めて、GPUへ反映する前の成果を返す。
    // 入れ子の実行が出したテクスチャの差分は、メインのウインドウの実行の差分より先に変換する。
    pub(in crate::表示の据え付けdef) fn try_画面を描いて変換する<画面: UIへ描く画面 + ?Sized>(
        &mut self,
        画面: &mut 画面,
        表: &RefCell<メインでないビューポートの表>,
    ) -> Result<UI描画の変換の成果<画面::操作>, 画面の描画Error<画面::操作>> {
        egui_winit::update_viewport_info(&mut self.メインの情報, self.winit統合.egui_ctx(), &self.ウィンドウ, false);
        let mut 入力 = self.winit統合.take_egui_input(&self.ウィンドウ);
        入力.viewports = 表.borrow_mut().メインの情報を受けて全部の情報を返す(self.メインの情報.clone());
        self.メインの情報.events.clear();
        let mut 包んだ画面 = 表の始めを知らせる画面 { 画面, 表 };
        let mut 成果 = self.変換器.try_入れ子の差分と画面を描いて変換する(&mut 包んだ画面, 入力, || 表.borrow_mut().テクスチャの差分を引き取る())?;
        self.winit統合.handle_platform_output(&self.ウィンドウ, 成果.osへの出力を引き取る());
        self.直近のuiを描いた範囲 = 成果.uiを描いた範囲(ウィンドウ寸法::new(self.ウィンドウ.inner_size().width, self.ウィンドウ.inner_size().height));
        Ok(成果)
    }

    // メインでないビューポートの1回の実行が描いた図形を、UI描画データにする。
    pub(in crate::表示の据え付けdef) fn 入れ子の図形を描画データにする(&self, 図形: 入れ子の描画の図形) -> (blitz_render::UI描画データ, 点あたり画素数) {
        self.変換器.図形を描画データにする(図形.図形, 図形.点あたり画素数)
    }
}
