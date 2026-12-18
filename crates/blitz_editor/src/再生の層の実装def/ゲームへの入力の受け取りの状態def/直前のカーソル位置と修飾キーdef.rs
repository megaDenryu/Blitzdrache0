//! @explain @purpose 直前のカーソル位置と修飾キー: 再生中に届いたウインドウの出来事から、欄を置いたウインドウの中のカーソルの物理画素の位置と、押している修飾キーを書き留める値。
//! マウスのボタンの出来事は位置を持たず、キーの出来事は修飾キーを持たないため、受け取っていないあいだも書き留めて、受け取りを始めるか止めるかの判定に使う。
use winit::dpi::PhysicalPosition;
use winit::event::WindowEvent;
use winit::keyboard::ModifiersState;

use super::振り分ける出来事;
use super::振り分ける出来事def::振り分ける入力;

/// @explain @purpose 直前のカーソル位置と修飾キーとは、欄を置いたウインドウの中でカーソルが最後にあった物理画素の位置(別のウインドウかウインドウの外にあれば無い)と、最後に通知を受けた修飾キーの状態の組のことである。出来事のたびに書き換えるため、設計解釈マーカーを付けない。
pub(super) struct 直前のカーソル位置と修飾キー {
    カーソル: Option<PhysicalPosition<f64>>,
    修飾キー: ModifiersState,
}

impl 直前のカーソル位置と修飾キー {
    /// @explain カーソルの位置が未取得で、どの修飾キーも押されていない状態の値。
    pub(super) fn new() -> Self {
        Self {
            カーソル: None,
            修飾キー: ModifiersState::empty(),
        }
    }

    /// @explain @contract 出来事がカーソルの移動か、カーソルがウインドウを出たことか、修飾キーの変化なら書き留める。カーソルは、欄を置いたウインドウから来た出来事だけを書き留め、別のウインドウのカーソルの移動は「欄を置いたウインドウの中に無い」として書き留める。
    pub(super) fn 書き留める(&mut self, 出来事: &振り分ける出来事<'_>) {
        let 欄を置いたウインドウの出来事か = !出来事.欄().別のウインドウの出来事か();
        let 振り分ける入力::ウインドウの出来事(ウインドウの出来事) = 出来事.入力() else {
            return;
        };
        match ウインドウの出来事 {
            WindowEvent::ModifiersChanged(修飾キー) => self.修飾キー = 修飾キー.state(),
            WindowEvent::CursorMoved { position, .. } => self.カーソル = 欄を置いたウインドウの出来事か.then_some(*position),
            WindowEvent::CursorLeft { .. } if 欄を置いたウインドウの出来事か => self.カーソル = None,
            _ => {}
        }
    }

    /// @explain 欄を置いたウインドウの中のカーソルの物理画素の位置。別のウインドウかウインドウの外にあれば無い。
    pub(super) fn カーソル(&self) -> Option<PhysicalPosition<f64>> {
        self.カーソル
    }

    /// @explain 最後に通知を受けた修飾キーの状態。
    pub(super) fn 修飾キー(&self) -> ModifiersState {
        self.修飾キー
    }
}
