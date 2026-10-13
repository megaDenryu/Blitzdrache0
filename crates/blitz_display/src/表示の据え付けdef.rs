//! 表示の据え付け。1つのウィンドウに結び付いたレンダラーと、eguiの入力と描画データへの変換を所有する。
//! イベントループ・編集文書・天空・カメラ・描画発行・画面の中身・起動引数・検収の報告は呼び出し側が持つ。
//! この部分木はエンジン・共通の設計語彙(blitz_design)・埋め込みシェーダーの組み立て・winit・egui・egui-winit・thiserrorだけを知り、ゲームの語彙を知らない。ゲームの実行ファイルとエディターが同じ部分木を使うためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断16」。

#[path = "表示の据え付けdef/uiの描画成果def.rs"]
mod uiの描画成果def;
#[path = "表示の据え付けdef/uiイベントの応答def.rs"]
mod uiイベントの応答def;
#[path = "表示の据え付けdef/ui入力の扱いdef.rs"]
mod ui入力の扱いdef;
#[path = "表示の据え付けdef/ui描画.rs"]
mod ui描画;
#[path = "表示の据え付けdef/再描画の要求def.rs"]
mod 再描画の要求def;
#[path = "表示の据え付けdef/既定の視点つきのレンダラーdef.rs"]
mod 既定の視点つきのレンダラーdef;
#[path = "表示の据え付けdef/既定の視点の後片付け.rs"]
mod 既定の視点の後片付け;
#[path = "表示の据え付けdef/有限の待ち時間def.rs"]
mod 有限の待ち時間def;
#[path = "表示の据え付けdef/画面の応答def.rs"]
mod 画面の応答def;
#[path = "表示の据え付けdef/画面の描画失敗def.rs"]
mod 画面の描画失敗def;
#[path = "表示の据え付けdef/粒子の描画の指定def.rs"]
mod 粒子の描画の指定def;
#[path = "表示の据え付けdef/表示の据え付けエラーdef.rs"]
mod 表示の据え付けエラーdef;
#[path = "表示の据え付けdef/表示の生成条件def.rs"]
mod 表示の生成条件def;
#[path = "表示の据え付けdef/重ね描きの描画の指定def.rs"]
mod 重ね描きの描画の指定def;

pub use crate::埋め込みシェーダーの組み立てdef::粒子のシェーダーKind;
pub use uiの描画成果def::UIの描画成果;
pub use uiイベントの応答def::UIイベントの応答;
pub use ui入力の扱いdef::UI入力の扱い;
pub use ui描画::UIへ描く画面;
pub use ui描画::{UIテクスチャの更新, UI描画の変換の成果, UI描画の変換器, 点あたり画素数, 物理画素の実数, 論理座標の矩形, 論理座標の矩形Error};
pub use 再描画の要求def::再描画の要求;
pub use 有限の待ち時間def::{有限の待ち時間, 有限の待ち時間Error};
pub use 画面の応答def::画面の応答;
pub use 画面の描画失敗def::画面の描画Error;
pub use 粒子の描画の指定def::粒子の描画の指定;
pub use 表示の据え付けエラーdef::表示の据え付けError;
pub use 表示の生成条件def::表示の生成条件;
pub use 重ね描きの描画の指定def::重ね描きの描画の指定;

use std::sync::Arc;

use blitz_render::{ウィンドウ寸法, レンダラー, 視点ごとの描画資源の番号};
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes};
use 既定の視点つきのレンダラーdef::既定の視点つきのレンダラー;

/// 1つのウィンドウと、そのウィンドウへ描くレンダラーと既定の視点(`既定の視点つきのレンダラーdef`)と、eguiの入力と描画変換を所有する。レンダラーもウィンドウの複製を所有し、描画面を破棄した後に手放す。
pub struct 表示の据え付け {
    描画: 既定の視点つきのレンダラー,
    ui: ui描画::UI描画の入力と変換,
    ウィンドウ: Arc<Window>,
}

impl 表示の据え付け {
    /// ウィンドウを作り、描画束を1つも持たないレンダラーとeguiを据える。イベントループはこの生成のあいだだけ借りる。
    pub fn try_new(event_loop: &ActiveEventLoop, 属性: WindowAttributes, 条件: 表示の生成条件) -> Result<Self, 表示の据え付けError> {
        let ウィンドウ = Arc::new(event_loop.create_window(属性)?);
        let 寸法 = ウィンドウ寸法::new(ウィンドウ.inner_size().width, ウィンドウ.inner_size().height);
        let 描画 = 既定の視点つきのレンダラー::try_new(条件.try_レンダラーを生成する(Arc::clone(&ウィンドウ), 寸法)?, 寸法)?;
        let ui = ui描画::UI描画の入力と変換::new(Arc::clone(&ウィンドウ));
        Ok(Self { 描画, ui, ウィンドウ })
    }

    /// 既定の視点の視点ごとの描画資源の番号。描画の入力の視点ごとの入力と、視点を名指す検収の読み戻しへ渡す。
    pub fn 既定の視点(&self) -> &視点ごとの描画資源の番号 {
        self.描画.既定の視点()
    }

    /// レンダラーの可変参照と既定の視点の番号を同時に貸す。描画は番号を借りたままレンダラーを可変で使うためである。
    pub fn レンダラーmutと既定の視点(&mut self) -> (&mut レンダラー, &視点ごとの描画資源の番号) {
        self.描画.レンダラーmutと既定の視点()
    }

    /// 描画・描画束の操作・差し替え・注入・読み戻し・計測に使うレンダラーの可変参照を貸す。
    pub fn レンダラーmut(&mut self) -> &mut レンダラー {
        &mut self.描画.レンダラー
    }

    /// レンダラーの読み取り用の参照を貸す。
    pub fn レンダラー(&self) -> &レンダラー {
        &self.描画.レンダラー
    }

    /// 呼び出し側がウィンドウを読んだり操作したりするための参照を貸す。
    pub fn ウィンドウ(&self) -> &Window {
        &self.ウィンドウ
    }

    /// 呼び出し側がテーマ・フォント・画像を設定するための、eguiの`Context`を貸す。
    pub fn eguiの本体(&self) -> &egui::Context {
        self.ui.eguiの本体()
    }

    /// UIへイベントを渡し、UIが消費したかと、UIが求めた再描画を返す。
    pub fn uiへイベントを渡す(&mut self, event: &WindowEvent, 扱い: UI入力の扱い) -> UIイベントの応答 {
        self.ui.uiへイベントを渡す(event, 扱い)
    }

    /// ウィンドウの物理寸法が変わったことをレンダラーへ伝える。
    pub fn 提示寸法の変更を通知する(&mut self) {
        self.描画.レンダラー.サイズ変更を通知する(self.物理寸法());
    }

    /// 所有するウィンドウの現在の物理寸法を返す。
    pub fn 物理寸法(&self) -> ウィンドウ寸法 {
        ウィンドウ寸法::new(self.ウィンドウ.inner_size().width, self.ウィンドウ.inner_size().height)
    }

    /// 画面を描き、OSへの出力とUIテクスチャの更新を反映して、UI描画データと最後の画面の応答と再描画の要求を返す。重ねる画面が無いフレームは、呼び出し側がこのメソッドを呼ばない。
    pub fn try_ui描画データを作る<画面: UIへ描く画面 + ?Sized>(&mut self, 画面: &mut 画面) -> Result<UIの描画成果<画面::操作>, 画面の描画Error<画面::操作>> {
        let mut 成果 = self.ui.try_画面を描いて変換する(画面)?;
        for 更新 in 成果.テクスチャの更新一覧を引き取る() {
            if let Err(原因) = self.描画.try_apply_uiテクスチャの更新(更新) {
                return Err(画面の描画Error::new(成果.into画面の応答(), 原因.into()));
            }
        }
        Ok(成果.into_uiの描画成果())
    }
}
