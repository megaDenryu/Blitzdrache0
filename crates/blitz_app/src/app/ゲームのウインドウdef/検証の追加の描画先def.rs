//! @explain @purpose @contract @see 検証の追加の描画先。スモークの検証計画だけが作る、既定の視点のほかの描画先であり、二つのウインドウの計画が使う2つ目の視点と、平行投影の完全な描き方の計画が使う平行投影の視点と、二つのウインドウの計画が開く2つ目のOSのウインドウとその描画先を持つ。
//! 2つ目の視点は既定の視点と同じ平行投影を受け取らない完全な描き方で作る。平行投影の視点は、平行投影の視点を受け取る完全な描き方で作る。平行投影を受け取らない完全な描き方の資源へは、平行投影の視点を型で渡せないためである。
//! 視点ごとの描画資源とウインドウの描画先の番号はレンダラーより先に消す必要があるため、持ち主のゲームのウインドウの`Drop`が`レンダラーへ返す`を呼ぶ。
//! 2つ目のウインドウの出来事のうち、寸法の変更だけをレンダラーへ渡す。ほかの出来事(入力・閉じる要求)は確認に使わないため受けない。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「操作」の「ウインドウの描画先を作る・消す」

use std::sync::Arc;

use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use blitz_render::{
    ウインドウの描画先の番号, ウインドウ寸法, シーンの描画寸法, レンダラー, 完全な描き方, 平行投影を受け取らない完全な描き方, 視点ごとの描画資源の作り方, 視点ごとの描画資源の番号
};

use crate::error::起動Error;
use crate::smoke::スモークアクション;
use crate::smoke::二つのウインドウの計画::二つのウインドウの動作;

struct 二つ目のウインドウ {
    ウインドウ: Arc<Window>,
    描画先: ウインドウの描画先の番号,
}

/// @explain スモークの検証計画だけが作る、既定の視点のほかの描画先。
#[derive(Default)]
pub(in crate::app) struct 検証の追加の描画先 {
    二つ目の視点: Option<視点ごとの描画資源の番号<平行投影を受け取らない完全な描き方>>, // 二つのウインドウの計画だけが、最初の描画で作る
    平行投影の視点: Option<視点ごとの描画資源の番号<完全な描き方>>,                     // 平行投影の完全な描き方の計画だけが、最初の描画で作る
    二つ目のウインドウ: Option<二つ目のウインドウ>,                                     // 二つのウインドウの計画だけが、起動時に開く
}

impl 検証の追加の描画先 {
    /// @explain 2つ目の視点を、まだ無ければ既定の視点と同じ平行投影を受け取らない完全な描き方で作る。寸法は最初の描画が矩形の寸法へ合わせ直す。
    pub(in crate::app) fn try_二つ目の視点を用意する(&mut self, レンダラー: &mut レンダラー, 寸法: シーンの描画寸法) -> Result<(), 起動Error> {
        if self.二つ目の視点.is_none() {
            self.二つ目の視点 = Some(レンダラー.視点ごとの描画資源格納先mut().try_視点ごとの描画資源を作る(視点ごとの描画資源の作り方::from寸法(寸法).with平行投影を受け取らない描き方())?);
        }
        Ok(())
    }

    pub(in crate::app) fn 二つ目の視点(&self) -> Option<&視点ごとの描画資源の番号<平行投影を受け取らない完全な描き方>> {
        self.二つ目の視点.as_ref()
    }

    /// @explain 平行投影の視点を、まだ無ければ平行投影の視点を受け取る完全な描き方で作る。寸法は最初の描画が矩形の寸法へ合わせ直す。
    pub(in crate::app) fn try_平行投影の視点を用意する(&mut self, レンダラー: &mut レンダラー, 寸法: シーンの描画寸法) -> Result<(), 起動Error> {
        if self.平行投影の視点.is_none() {
            self.平行投影の視点 = Some(レンダラー.視点ごとの描画資源格納先mut().try_視点ごとの描画資源を作る(視点ごとの描画資源の作り方::from寸法(寸法))?);
        }
        Ok(())
    }

    pub(in crate::app) fn 平行投影の視点の番号(&self) -> Option<&視点ごとの描画資源の番号<完全な描き方>> {
        self.平行投影の視点.as_ref()
    }

    /// @explain @contract 2つ目のOSのウインドウを開き、レンダラーにその描画先を作らせる。イベントループはこの生成のあいだだけ借りる。
    pub(in crate::app) fn try_二つ目のウインドウを開く(&mut self, event_loop: &ActiveEventLoop, レンダラー: &mut レンダラー, 寸法: ウインドウ寸法) -> Result<(), 起動Error> {
        let 属性 = Window::default_attributes().with_title("Blitzdrache 2つ目のウインドウ").with_inner_size(PhysicalSize::new(寸法.幅(), 寸法.高さ()));
        let ウインドウ = Arc::new(event_loop.create_window(属性)?);
        let 実際の寸法 = ウインドウ寸法::new(ウインドウ.inner_size().width, ウインドウ.inner_size().height);
        let ハンドルの元: Arc<dyn blitz_render::ウインドウのハンドルの元> = ウインドウ.clone();
        let 描画先 = レンダラー.ウインドウの描画先の表mut().try_ウインドウの描画先を作る(ハンドルの元, 実際の寸法)?;
        self.二つ目のウインドウ = Some(二つ目のウインドウ { ウインドウ, 描画先 });
        Ok(())
    }

    pub(in crate::app) fn 二つ目のウインドウの描画先(&self) -> Option<&ウインドウの描画先の番号> {
        self.二つ目のウインドウ.as_ref().map(|開いた| &開いた.描画先)
    }

    /// @explain 二つのウインドウの計画が寸法を変える描画機会なら、2つ目のウインドウの寸法の変更をOSへ頼む。変わった寸法は、後で届く寸法の変更の出来事がレンダラーへ渡す。
    pub(in crate::app) fn 二つ目のウインドウの寸法の変更を頼む(&self, アクション: スモークアクション) {
        if let (Some(開いた), スモークアクション::二つのウインドウ(二つのウインドウの動作::二つ目のウインドウの寸法を変えて描く(寸法))) = (&self.二つ目のウインドウ, アクション) {
            let _ = 開いた.ウインドウ.request_inner_size(PhysicalSize::new(寸法.幅(), 寸法.高さ()));
        }
    }

    /// @explain 出来事が2つ目のウインドウのものか。2つ目のウインドウの寸法の変更は、ここでレンダラーへ渡す。
    pub(in crate::app) fn try_二つ目のウインドウの出来事を受ける(&self, window_id: WindowId, event: &WindowEvent, レンダラー: &mut レンダラー) -> Result<bool, 起動Error> {
        let Some(開いた) = self.二つ目のウインドウ.as_ref().filter(|開いた| 開いた.ウインドウ.id() == window_id) else {
            return Ok(false);
        };
        if let WindowEvent::Resized(寸法) = event {
            レンダラー.ウインドウの描画先の表mut().try_ウインドウの描画先の寸法変更を通知する(&開いた.描画先, ウインドウ寸法::new(寸法.width, 寸法.height))?;
        }
        Ok(true)
    }

    /// @explain @contract @purpose 作った視点と描画先をレンダラーへ返して消す。ゲームのウインドウの破棄のときに、レンダラーより先に1回だけ呼ぶ。
    /// 消すことはGPUの完了を待たない破棄待ちへの預け入れであり、番号はこのレンダラーが出したものであるため失敗しない。
    /// 失敗を返す先が無いため、失敗したときはレンダラーの破棄の検査が残った番号を報告する。
    pub(in crate::app) fn レンダラーへ返す(&mut self, レンダラー: &mut レンダラー) {
        if let Some(番号) = self.二つ目の視点.take() {
            let _ = レンダラー.視点ごとの描画資源格納先mut().try_視点ごとの描画資源を消す(番号);
        }
        if let Some(番号) = self.平行投影の視点.take() {
            let _ = レンダラー.視点ごとの描画資源格納先mut().try_視点ごとの描画資源を消す(番号);
        }
        if let Some(開いた) = self.二つ目のウインドウ.take() {
            let _ = レンダラー.ウインドウの描画先の表mut().try_ウインドウの描画先を消す(開いた.描画先);
        }
    }
}
