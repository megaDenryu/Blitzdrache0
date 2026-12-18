//! @purpose @explain @contract UI描画の入力と変換: メインのウインドウの egui-winit の状態と、egui へ渡すメインのウインドウの位置と大きさの情報と、UI描画の変換器を持ち、メインのウインドウイベントを egui の入力へ溜め、全部のビューポートの情報を入れた入力で画面を描いて変換する型。
//! メインでないビューポートの入れ子の実行は画面の描画の途中で起きるため、その実行が出したテクスチャの差分は、メインのウインドウの実行の差分より先に変換する。
//! メインのウインドウ宛ての命令は、そのウインドウとメインのビューポート情報へ反映する。スクリーンショットや切り取り・コピー・貼り付けの要求は、受け取り先が無いため捨てる。Close はメインのビューポート情報にイベントを積み、次の入力へ渡す。

use super::{UIを描いた範囲の計算の有無, UIを描く画面, UIイベントの応答, UI入力の扱い, UI描画の変換器, UI描画の変換結果};
use std::cell::RefCell;
use std::sync::Arc;
use winit::event::WindowEvent;
#[cfg(feature = "読み上げ対応")]
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use super::super::メインでないウインドウ::{メインでないビューポートの表, 入れ子の描画の図形, 表へ実行の開始を知らせる画面};
use super::super::画面の描画Error;

// @explain UI描画の入力と変換は、egui-winitが入力とOSへの出力に使うメインのウインドウへの共有参照と、egui へ渡すメインのウインドウの位置と大きさの情報を保持する。UIテクスチャの更新をレンダラーへ反映するのは、レンダラーを持つアプリのウインドウである。
pub(in crate::アプリのウインドウdef) struct UI描画の入力と変換 {
    pub(in crate::アプリのウインドウdef) テクスチャの辺の上限: Option<usize>,
    変換器: UI描画の変換器,
    egui_winitの状態: egui_winit::State,
    ウインドウ: Arc<Window>,
    メインのビューポート情報: egui::ViewportInfo,
}

impl UI描画の入力と変換 {
    pub(in crate::アプリのウインドウdef) fn new(ウインドウ: Arc<Window>, uiを描いた範囲の計算: UIを描いた範囲の計算の有無, テクスチャの辺の上限: Option<usize>) -> Self {
        let コンテキスト = egui::Context::default();
        let 初期の論理画素あたりの物理画素数 = egui_winit::pixels_per_point(&コンテキスト, &ウインドウ);
        let egui_winitの状態 = egui_winit::State::new(コンテキスト.clone(), egui::ViewportId::ROOT, ウインドウ.as_ref(), Some(初期の論理画素あたりの物理画素数), ウインドウ.theme(), None);
        let mut メインのビューポート情報 = egui::ViewportInfo::default();
        egui_winit::update_viewport_info(&mut メインのビューポート情報, &コンテキスト, &ウインドウ, true);
        Self {
            テクスチャの辺の上限,
            変換器: UI描画の変換器::new(コンテキスト, uiを描いた範囲の計算),
            egui_winitの状態,
            ウインドウ,
            メインのビューポート情報,
        }
    }

    pub(in crate::アプリのウインドウdef) fn メインのウインドウ(&self) -> &Arc<Window> {
        &self.ウインドウ
    }

    pub(in crate::アプリのウインドウdef) fn eguiのコンテキスト(&self) -> &egui::Context {
        self.egui_winitの状態.egui_ctx()
    }

    pub(in crate::アプリのウインドウdef) fn uiへウインドウイベントを渡す(&mut self, ウインドウイベント: &WindowEvent, 扱い: UI入力の扱い) -> UIイベントの応答 {
        match 扱い {
            UI入力の扱い::渡す => UIイベントの応答::from_eguiの応答(self.egui_winitの状態.on_window_event(&self.ウインドウ, ウインドウイベント)),
            UI入力の扱い::渡さない => UIイベントの応答::渡さなかった(),
        }
    }

    // @contract @external メインのウインドウの egui-winit の状態へ、読み上げ対応(AccessKit)の受け口をつなぐ。メインのウインドウが見えない間に呼ぶ(見えるウインドウへつなぐと、AccessKit が止まる)。
    #[cfg(feature = "読み上げ対応")]
    pub(in crate::アプリのウインドウdef) fn set読み上げ対応<出来事: From<egui_winit::accesskit_winit::Event> + Send + 'static>(
        &mut self, イベントループ: &ActiveEventLoop, 出来事の送り手: winit::event_loop::EventLoopProxy<出来事>
    ) {
        self.egui_winitの状態.init_accesskit(イベントループ, &self.ウインドウ, 出来事の送り手);
    }

    // @explain 読み上げ対応の出来事を受ける。最初の木の求めと動作の求めは、描き直しを求める(次の描画で egui が木を作って送る・動作を egui の入力として扱う)。読み上げの終わりは見た目に影響しないので、描き直しを求めない。
    #[cfg(feature = "読み上げ対応")]
    pub(in crate::アプリのウインドウdef) fn on読み上げ対応の出来事(&mut self, 出来事: egui_winit::accesskit_winit::WindowEvent) {
        use egui_winit::accesskit_winit::WindowEvent;
        match 出来事 {
            WindowEvent::InitialTreeRequested => {
                self.egui_winitの状態.egui_ctx().enable_accesskit();
                self.ウインドウ.request_redraw();
            }
            WindowEvent::ActionRequested(要求) => {
                self.egui_winitの状態.on_accesskit_action_request(要求);
                self.ウインドウ.request_redraw();
            }
            WindowEvent::AccessibilityDeactivated => self.egui_winitの状態.egui_ctx().disable_accesskit(),
        }
    }

    // @explain winitの入力を取り出し、全部のビューポートの位置と大きさの情報を入れて画面を描き、OSへの出力をウインドウへ反映し、メインでないビューポートへの命令を表へ渡して、GPUへ反映する前の変換結果を返す。
    // 入れ子の実行が出したテクスチャの差分は、メインのウインドウの実行の差分より先に変換する。
    pub(in crate::アプリのウインドウdef) fn try_画面を描いて変換する<画面: UIを描く画面 + ?Sized>(
        &mut self,
        画面: &mut 画面,
        表: &RefCell<メインでないビューポートの表>,
    ) -> Result<UI描画の変換結果<画面::操作>, 画面の描画Error<画面::操作>> {
        egui_winit::update_viewport_info(&mut self.メインのビューポート情報, self.egui_winitの状態.egui_ctx(), &self.ウインドウ, false);
        let mut 入力 = self.egui_winitの状態.take_egui_input(&self.ウインドウ);
        入力.max_texture_side = self.テクスチャの辺の上限;
        入力.viewports = 表.borrow_mut().メインのビューポート情報を更新して全ビューポート情報を返す(self.メインのビューポート情報.clone());
        self.メインのビューポート情報.events.clear();
        let mut 実行開始を知らせる画面 = 表へ実行の開始を知らせる画面 { 画面, 表 };
        let mut 変換結果 = self.変換器.try_画面を描き入れ子の差分とあわせて変換する(&mut 実行開始を知らせる画面, 入力, || 表.borrow_mut().takeテクスチャの差分list())?;
        self.egui_winitの状態.handle_platform_output(&self.ウインドウ, 変換結果.take_osへの出力());
        egui_winit::process_viewport_commands(
            self.egui_winitの状態.egui_ctx(),
            &mut self.メインのビューポート情報,
            変換結果.takeメインのウインドウへの命令list(),
            &self.ウインドウ,
            &mut egui::ahash::HashSet::default(),
        );
        表.borrow_mut().命令を渡す(self.egui_winitの状態.egui_ctx(), 変換結果.takeメインでないビューポートへの命令());
        Ok(変換結果)
    }

    // @explain メインでないビューポートの1回の実行が描いた図形を、UI描画データにする。変換器が持つ変換済みの使い回すメッシュを書き換えるため`&mut self`である。
    pub(in crate::アプリのウインドウdef) fn 入れ子の図形を描画データにする(&mut self, 図形: 入れ子の描画の図形) -> blitz_render::UI描画データ {
        self.変換器.図形を描画データにする(図形.図形, 図形.論理画素あたりの物理画素数)
    }
}
