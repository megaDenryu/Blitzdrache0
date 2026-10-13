//! 検証の追加の描画先。スモークの検証計画だけが作る、既定の視点のほかの描画先であり、二つの視点の計画と二つのウインドウの計画が使う2つ目の視点と、二つのウインドウの計画が開く2つ目のOSのウインドウとその描画先を持つ。
//! 視点ごとの描画資源とウインドウの描画先の番号はレンダラーより先に消す必要があるため、持ち主の画面の据え付けの`Drop`が`レンダラーへ返す`を呼ぶ。
//! 2つ目のウインドウの出来事のうち、寸法の変更だけをレンダラーへ渡す。ほかの出来事(入力・閉じる要求)は検証に使わないため受けない。
//! 参照: `_doc/設計/レンダラーと表示の据え付けのAPI.md`「操作」の「ウインドウの描画先を作る・消す」

use std::sync::Arc;

use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use blitz_render::{ウィンドウ寸法, ウインドウの描画先の番号, シーンの描画寸法, レンダラー, 描き方, 視点ごとの描画資源の作り方, 視点ごとの描画資源の番号};

use crate::error::起動Error;

/// 2つ目のOSのウインドウと、レンダラーが持つその描画先の番号。
struct 二つ目のウインドウ {
    ウィンドウ: Arc<Window>,
    描画先: ウインドウの描画先の番号,
}

/// スモークの検証計画だけが作る、既定の視点のほかの描画先。
#[derive(Default)]
pub(in crate::app) struct 検証の追加の描画先 {
    二つ目の視点: Option<視点ごとの描画資源の番号>, // 二つの視点と二つのウインドウの計画だけが、最初の描画で作る
    二つ目のウインドウ: Option<二つ目のウインドウ>, // 二つのウインドウの計画だけが、起動時に開く
}

impl 検証の追加の描画先 {
    /// 2つ目の視点を、まだ無ければ既定の視点と同じ描き方で作る。寸法は最初の描画が矩形の寸法へ合わせ直す。
    pub(in crate::app) fn try_二つ目の視点を用意する(&mut self, レンダラー: &mut レンダラー, 寸法: シーンの描画寸法) -> Result<(), 起動Error> {
        if self.二つ目の視点.is_none() {
            self.二つ目の視点 = Some(レンダラー.try_視点ごとの描画資源を作る(視点ごとの描画資源の作り方::new(描き方::完全な描き方, 寸法))?);
        }
        Ok(())
    }

    pub(in crate::app) fn 二つ目の視点(&self) -> Option<&視点ごとの描画資源の番号> {
        self.二つ目の視点.as_ref()
    }

    /// 2つ目のOSのウインドウを開き、レンダラーにその描画先を作らせる。イベントループはこの生成のあいだだけ借りる。
    pub(in crate::app) fn try_二つ目のウインドウを開く(&mut self, event_loop: &ActiveEventLoop, レンダラー: &mut レンダラー, 寸法: ウィンドウ寸法) -> Result<(), 起動Error> {
        let 属性 = Window::default_attributes().with_title("Blitzdrache 2つ目のウインドウ").with_inner_size(PhysicalSize::new(寸法.幅(), 寸法.高さ()));
        let ウィンドウ = Arc::new(event_loop.create_window(属性)?);
        let 実際の寸法 = ウィンドウ寸法::new(ウィンドウ.inner_size().width, ウィンドウ.inner_size().height);
        let ハンドルの元: Arc<dyn blitz_render::ウィンドウのハンドルの元> = Arc::clone(&ウィンドウ);
        let 描画先 = レンダラー.try_ウインドウの描画先を作る(ハンドルの元, 実際の寸法)?;
        self.二つ目のウインドウ = Some(二つ目のウインドウ { ウィンドウ, 描画先 });
        Ok(())
    }

    pub(in crate::app) fn 二つ目のウインドウの描画先(&self) -> Option<&ウインドウの描画先の番号> {
        self.二つ目のウインドウ.as_ref().map(|開いた| &開いた.描画先)
    }

    /// 2つ目のウインドウの寸法の変更をOSへ頼む。変わった寸法は、後で届く寸法の変更の出来事がレンダラーへ渡す。
    pub(in crate::app) fn 二つ目のウインドウの寸法の変更を頼む(&self, 寸法: ウィンドウ寸法) {
        if let Some(開いた) = &self.二つ目のウインドウ {
            let _ = 開いた.ウィンドウ.request_inner_size(PhysicalSize::new(寸法.幅(), 寸法.高さ()));
        }
    }

    /// 出来事が2つ目のウインドウのものか。2つ目のウインドウの寸法の変更は、ここでレンダラーへ渡す。
    pub(in crate::app) fn try_二つ目のウインドウの出来事を受ける(&self, window_id: WindowId, event: &WindowEvent, レンダラー: &mut レンダラー) -> Result<bool, 起動Error> {
        let Some(開いた) = self.二つ目のウインドウ.as_ref().filter(|開いた| 開いた.ウィンドウ.id() == window_id) else {
            return Ok(false);
        };
        if let WindowEvent::Resized(寸法) = event {
            レンダラー.try_ウインドウの描画先のサイズ変更を通知する(&開いた.描画先, ウィンドウ寸法::new(寸法.width, 寸法.height))?;
        }
        Ok(true)
    }

    /// 作った視点と描画先をレンダラーへ返して消す。画面の据え付けの破棄のときに、レンダラーより先に1回だけ呼ぶ。
    /// 消すことはGPUの完了を待たない破棄待ちへの預け入れであり、番号はこのレンダラーが出したものであるため失敗しない。
    /// 失敗を返す先が無いため、失敗したときはレンダラーの破棄の検査が残った番号を報告する。
    pub(in crate::app) fn レンダラーへ返す(&mut self, レンダラー: &mut レンダラー) {
        if let Some(番号) = self.二つ目の視点.take() {
            let _ = レンダラー.try_視点ごとの描画資源を消す(番号);
        }
        if let Some(開いた) = self.二つ目のウインドウ.take() {
            let _ = レンダラー.try_ウインドウの描画先を消す(開いた.描画先);
        }
    }
}
