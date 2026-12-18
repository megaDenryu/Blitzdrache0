//! @explain @see 開いたビューポート: OS のウインドウを作り終えたメインでないビューポート1つが持つ、OS のウインドウと、そのウインドウの egui の入力の状態と、egui へ渡すウインドウの位置と大きさと、直前の描画で文字を打っていたかの組。
//! この型は、そのウインドウの OS の出来事を egui の入力へ書き留め、即時のビューポートの実行の前に入力を取り出し、実行の後に OS への出力をそのウインドウへ反映する。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「アプリのウインドウ」、SengenEgui の `docs/他のリポジトリで使う.md`「eframe 以外の起動の部分」。

use std::sync::Arc;

use blitz_render::ウインドウ寸法;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes};

/// @explain @purpose 開いたビューポートとは、メインでないビューポートの OS のウインドウと、egui の入力の状態と、ウインドウの位置と大きさの情報と、直前の描画で文字を打っていたかの組のことである。出来事と描画のたびに書き換えるため、設計解釈マーカーを付けない。
pub(in crate::アプリのウインドウdef) struct 開いたビューポート {
    ウインドウ: Arc<Window>,
    egui_winitの状態: egui_winit::State,
    情報: egui::ViewportInfo,
    文字を打っているか: bool, // 直前の描画で、このウインドウの入力欄が文字を受け付けていたか
}

impl 開いたビューポート {
    /// @explain @external 積み重ねた設定で、メインのウインドウを持ち主とする OS のウインドウを作り、開いたビューポートにする。持ち主のあるウインドウは、いつも持ち主より前に出る。
    pub(in crate::アプリのウインドウdef) fn try_ウインドウを作って開く(
        イベントループ: &ActiveEventLoop,
        本体: &egui::Context,
        識別子: egui::ViewportId,
        設定: &egui::ViewportBuilder,
        持ち主: &Window,
    ) -> Result<Self, winit::error::OsError> {
        let 属性 = 持ち主にする(egui_winit::create_winit_window_attributes(本体, 設定.clone()), 持ち主);
        let ウインドウ = Arc::new(イベントループ.create_window(属性)?);
        egui_winit::apply_viewport_builder_to_window(本体, &ウインドウ, 設定);
        Ok(Self::new(本体, 識別子, ウインドウ))
    }

    // @explain @external 作ったばかりの OS のウインドウから作る。位置と大きさの情報は、作った直後の値で埋める。メインでないビューポートはどれもメインのウインドウの中身を組む関数が開くため、親はメインのウインドウである。
    fn new(本体: &egui::Context, 識別子: egui::ViewportId, ウインドウ: Arc<Window>) -> Self {
        let 倍率 = egui_winit::pixels_per_point(本体, &ウインドウ);
        let egui_winitの状態 = egui_winit::State::new(本体.clone(), 識別子, ウインドウ.as_ref(), Some(倍率), ウインドウ.theme(), None);
        let mut 情報 = egui::ViewportInfo {
            parent: Some(egui::ViewportId::ROOT),
            ..Default::default()
        };
        egui_winit::update_viewport_info(&mut 情報, 本体, &ウインドウ, true);
        Self {
            ウインドウ,
            egui_winitの状態,
            情報,
            文字を打っているか: false,
        }
    }

    pub(in crate::アプリのウインドウdef) fn ウインドウ(&self) -> &Arc<Window> {
        &self.ウインドウ
    }

    pub(in crate::アプリのウインドウdef) fn 物理寸法(&self) -> ウインドウ寸法 {
        ウインドウ寸法::new(self.ウインドウ.inner_size().width, self.ウインドウ.inner_size().height)
    }

    pub(in crate::アプリのウインドウdef) fn 情報(&self) -> &egui::ViewportInfo {
        &self.情報
    }

    pub(in crate::アプリのウインドウdef) fn 文字を打っているか(&self) -> bool {
        self.文字を打っているか
    }

    /// @explain このウインドウが最後に受けた修飾キーの変化から決まる、今押している修飾キー。
    pub(in crate::アプリのウインドウdef) fn 修飾キー(&self) -> egui::Modifiers {
        self.egui_winitの状態.egui_input().modifiers
    }

    /// @explain このウインドウへ来た OS の出来事を egui の入力へ書き留め、egui が再描画を求めたかを返す。閉じるボタンと Alt+F4 は、閉じる要求として次の実行の入力に入れる。
    pub(in crate::アプリのウインドウdef) fn on出来事(&mut self, 出来事: &WindowEvent) -> bool {
        if matches!(出来事, WindowEvent::CloseRequested) {
            self.情報.events.push(egui::ViewportEvent::Close);
            return true;
        }
        self.egui_winitの状態.on_window_event(&self.ウインドウ, 出来事).repaint
    }

    /// @explain @external egui がこのウインドウへ求めた命令(積み重ねた設定の変化から出た題名・最小の大きさや、中身を組む関数が送った位置・最大化など)を、このウインドウへ適用する。スクリーンショットと切り取り・コピー・貼り付けの求めは、egui-winit が適用せずに返す求めであり、受け取る先が無いため捨てる。
    pub(in crate::アプリのウインドウdef) fn 命令を適用する(&mut self, 本体: &egui::Context, 命令: Vec<egui::ViewportCommand>) {
        if 命令.is_empty() {
            return;
        }
        egui_winit::process_viewport_commands(本体, &mut self.情報, 命令, &self.ウインドウ, &mut egui::ahash::HashSet::default());
    }

    /// @explain 即時のビューポートの実行の前に、位置と大きさの情報を今のウインドウに合わせる。
    pub(in crate::アプリのウインドウdef) fn 情報を今のウインドウに合わせる(&mut self, 本体: &egui::Context) {
        egui_winit::update_viewport_info(&mut self.情報, 本体, &self.ウインドウ, false);
    }

    /// @explain @coupled 書き留めた入力を取り出し、閉じる要求を届けたものとして消す。全部のビューポートの情報は、呼び出し側が後で入れる。
    pub(in crate::アプリのウインドウdef) fn take_eguiの入力(&mut self) -> egui::RawInput {
        self.情報.events.clear();
        self.egui_winitの状態.take_egui_input(&self.ウインドウ)
    }

    /// @explain 即時のビューポートの実行が出した OS への出力をこのウインドウへ反映し、入力欄が文字を受け付けていたかを書き留める。
    pub(in crate::アプリのウインドウdef) fn osへの出力を反映する(&mut self, 出力: egui::PlatformOutput) {
        self.文字を打っているか = 出力.ime.is_some();
        self.egui_winitの状態.handle_platform_output(&self.ウインドウ, 出力);
    }
}

// @explain @external メインでないウインドウを、メインのウインドウを持ち主とする OS のウインドウにする。持ち主のあるウインドウは、いつも持ち主より前に出る。
#[cfg(windows)]
fn 持ち主にする(属性: WindowAttributes, 持ち主: &Window) -> WindowAttributes {
    use winit::platform::windows::WindowAttributesExtWindows;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match 持ち主.window_handle().map(|ハンドル| ハンドル.as_raw()) {
        Ok(RawWindowHandle::Win32(ハンドル)) => 属性.with_owner_window(ハンドル.hwnd.get()),
        _ => 属性,
    }
}

// @explain @external ウインドウに持ち主を設定する手段を Windows でしか使わないため、ほかの OS では属性をそのまま使う。
#[cfg(not(windows))]
fn 持ち主にする(属性: WindowAttributes, _持ち主: &Window) -> WindowAttributes {
    属性
}
