//! カーソルを置く操作: シーンビュー4つの自動テストの操作が、人がシーンビューの欄の上へカーソルを置くのと同じに、カーソルを矩形の中心へ動かすウィンドウの出来事を流す操作。
//! 見本を当てる前に流し、揃える流れが残すシーンビュー(操作中のシーンビュー)を、人の入力と同じ経路で決めるために使う。ホイールを回す前にも、手順の表の別の手順で、回す相手の欄の上へ同じ出来事を流す。目的を果たした後は、カーソルがウインドウを出た出来事を流す。
//! 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.6」の U5a2b の行

use blitz_design::{MValueObject, M不変Data};
use blitz_render::シーンを描く矩形;
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, WindowEvent};

/// カーソルを置く操作とは、ウインドウの中の物理画素の位置へカーソルを動かす操作のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct カーソルを置く操作 {
    位置: PhysicalPosition<f64>,
}

impl M不変Data for カーソルを置く操作 {}
impl MValueObject for カーソルを置く操作 {}

impl カーソルを置く操作 {
    /// 矩形の中心へカーソルを置く操作。
    pub(crate) fn from矩形の中心(矩形: シーンを描く矩形) -> Self {
        let (横, 縦) = (矩形.原点().横() + 矩形.寸法().幅() / 2, 矩形.原点().縦() + 矩形.寸法().高さ() / 2);
        Self {
            位置: PhysicalPosition::new(f64::from(横), f64::from(縦)),
        }
    }

    /// 人がカーソルをウインドウの外へ出したときにウィンドウが受ける出来事(カーソルがウインドウを出た出来事)。欄の外へ出ただけでは流れず、受け取る側はカーソルがウインドウを出たと読み、欄を含む全部のカーソルの位置の記憶を捨てる。カーソルの位置を持たないため、関連関数である。
    pub(crate) fn toカーソルがウインドウを出た出来事() -> WindowEvent {
        WindowEvent::CursorLeft { device_id: DeviceId::dummy() }
    }

    /// 人がカーソルを動かしたときにウィンドウが受ける出来事。装置の識別子は winit がテスト用に答える値である。
    pub(crate) fn toウィンドウの出来事(&self) -> WindowEvent {
        WindowEvent::CursorMoved {
            device_id: DeviceId::dummy(),
            position: self.位置,
        }
    }
}
