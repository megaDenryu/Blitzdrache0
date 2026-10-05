//! 表示の据え付け。1つのウインドウに結び付いたレンダラーと、eguiの入力と描画データへの変換を所有する。
//! イベントループ・編集文書・天空・カメラ・描画発行・画面の中身・起動引数・検収の報告は呼び出し側が持つ。
//! この部分木はエンジン・blitz_shader_spirv・winit・egui・egui-winit・thiserrorだけを知り、ゲームの語彙を知らない。後でこの部分木を中身を変えずに共有のクレートへ移すためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」。

#[path = "表示の据え付けの定義/uiの描画成果の定義.rs"]
mod uiの描画成果の定義;
#[path = "表示の据え付けの定義/uiイベントの応答の定義.rs"]
mod uiイベントの応答の定義;
#[path = "表示の据え付けの定義/ui入力の扱いの定義.rs"]
mod ui入力の扱いの定義;
#[path = "表示の据え付けの定義/ui描画.rs"]
pub(crate) mod ui描画;
#[path = "表示の据え付けの定義/シェーダー.rs"]
pub(crate) mod シェーダー;
#[path = "表示の据え付けの定義/再描画の要求の定義.rs"]
mod 再描画の要求の定義;
#[path = "表示の据え付けの定義/粒子のシェーダーの種類の定義.rs"]
mod 粒子のシェーダーの種類の定義;
#[path = "表示の据え付けの定義/粒子の描画の指定の定義.rs"]
mod 粒子の描画の指定の定義;
#[path = "表示の据え付けの定義/表示の据え付けエラーの定義.rs"]
mod 表示の据え付けエラーの定義;
#[path = "表示の据え付けの定義/表示の生成条件の定義.rs"]
mod 表示の生成条件の定義;

pub use uiの描画成果の定義::UIの描画成果;
pub use uiイベントの応答の定義::UIイベントの応答;
pub use ui入力の扱いの定義::UI入力の扱い;
pub use ui描画::UIへ描く画面;
pub use 再描画の要求の定義::再描画の要求;
pub use 粒子のシェーダーの種類の定義::粒子のシェーダーの種類;
pub use 粒子の描画の指定の定義::粒子の描画の指定;
pub use 表示の据え付けエラーの定義::表示の据え付けエラー;
pub use 表示の生成条件の定義::表示の生成条件;

use std::sync::Arc;

use blitz_render::{ウィンドウ寸法, レンダラー};
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes, WindowId};

/// 1つのウインドウと、そのウインドウへ描くレンダラーと、eguiの入力と描画変換を所有する。レンダラーもウインドウの複製を所有し、描画面を破棄した後に手放す。
pub struct 表示の据え付け {
    レンダラー: レンダラー,
    ui: ui描画::UI描画の入力と変換,
    ウインドウ: Arc<Window>,
}

impl 表示の据え付け {
    /// ウインドウを作り、描画束を1つも持たないレンダラーとeguiを据える。イベントループはこの生成のあいだだけ借りる。
    pub fn 生成する(event_loop: &ActiveEventLoop, 属性: WindowAttributes, 条件: 表示の生成条件) -> Result<Self, 表示の据え付けエラー> {
        let ウインドウ = Arc::new(event_loop.create_window(属性)?);
        let レンダラー = 条件.レンダラーを生成する(Arc::clone(&ウインドウ))?;
        let ui = ui描画::UI描画の入力と変換::生成する(&ウインドウ);
        Ok(Self { レンダラー, ui, ウインドウ })
    }

    /// 描画・描画束の操作・差し替え・注入・読み戻し・計測に使うレンダラーの可変参照を貸す。
    pub fn レンダラーを借りる(&mut self) -> &mut レンダラー {
        &mut self.レンダラー
    }

    /// レンダラーの読み取り用の参照を貸す。
    pub fn レンダラーを見る(&self) -> &レンダラー {
        &self.レンダラー
    }

    /// 呼び出し側がウインドウを読んだり操作したりするための参照を貸す。
    pub fn ウインドウを見る(&self) -> &Window {
        &self.ウインドウ
    }

    /// 所有するウインドウの識別子を返す。
    pub fn ウインドウの識別子(&self) -> WindowId {
        self.ウインドウ.id()
    }

    /// 呼び出し側がテーマ・フォント・画像を設定するための、eguiの`Context`を貸す。
    pub fn eguiの本体を見る(&self) -> &egui::Context {
        self.ui.eguiの本体を見る()
    }

    /// UIへイベントを渡し、UIが消費したかと、UIが求めた再描画を返す。
    pub fn uiへイベントを渡す(&mut self, event: &WindowEvent, 扱い: UI入力の扱い) -> UIイベントの応答 {
        self.ui.uiへイベントを渡す(&self.ウインドウ, event, 扱い)
    }

    /// ウインドウの物理寸法が変わったことをレンダラーへ伝える。
    pub fn 提示寸法の変更を通知する(&mut self, 寸法: ウィンドウ寸法) {
        self.レンダラー.サイズ変更を通知する(寸法);
    }

    /// winitへ次の描画を求める。いつ呼ぶかと待ち方は呼び出し側が決める。
    pub fn 次の描画を要求する(&self) {
        self.ウインドウ.request_redraw();
    }

    /// 画面を描き、OSへの出力とUIテクスチャの更新を反映して、UI描画データと再描画の要求を返す。画面がNoneのときは入力を取り出さず、eguiを実行しない。
    pub fn ui描画データを作る(&mut self, 画面: Option<&mut dyn UIへ描く画面>) -> Result<UIの描画成果, 表示の据え付けエラー> {
        self.ui.ui描画データを作る(&self.ウインドウ, &mut self.レンダラー, 画面)
    }
}
