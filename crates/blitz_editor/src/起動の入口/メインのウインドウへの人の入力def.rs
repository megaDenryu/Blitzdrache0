//! メインのウインドウへの人の入力: 開発用の起動が、人がメインのウインドウの上でカーソルを動かすか、カーソルをウインドウの外へ出すか、ホイールを回したときと同じ入力を行わせるための、winit の型を持たない値。
//! 本体は、この値から winit のウインドウの出来事を作り、人の入力と同じ出来事の受け取りへ流す。winit の出来事には内部可変性を持つ寸法の書き手を持つ選択肢があり、不変の値として公開できないためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::提示画像の中の物理画素の位置;
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, MouseScrollDelta, TouchPhase, WindowEvent};

/// メインのウインドウへの人の入力とは、メインのウインドウの提示画像の中の物理画素の位置へカーソルを動かすことか、カーソルをウインドウの外へ出すことか、ホイールを奥へ1目盛り回すことのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum メインのウインドウへの人の入力 {
    /// カーソルを、メインのウインドウの提示画像の左上の角から測った物理画素の位置へ動かす。
    カーソルを動かす(提示画像の中の物理画素の位置),
    /// カーソルをウインドウの外へ出す。受け取る側は、欄を含む全部のカーソルの位置の記憶を捨てる。
    カーソルがウインドウを出る,
    /// ホイールを奥へ1目盛り回す。
    ホイールを奥へ1目盛り回す,
}

impl M不変Data for メインのウインドウへの人の入力 {}
impl MValueObject for メインのウインドウへの人の入力 {}

impl メインのウインドウへの人の入力 {
    /// 人が同じ入力をしたときにメインのウインドウが受ける出来事。装置の識別子は winit がテスト用に答える値である。
    pub(crate) fn toウインドウの出来事(self) -> WindowEvent {
        match self {
            Self::カーソルを動かす(位置) => WindowEvent::CursorMoved {
                device_id: DeviceId::dummy(),
                position: PhysicalPosition::new(f64::from(位置.横()), f64::from(位置.縦())),
            },
            Self::カーソルがウインドウを出る => WindowEvent::CursorLeft { device_id: DeviceId::dummy() },
            Self::ホイールを奥へ1目盛り回す => WindowEvent::MouseWheel {
                device_id: DeviceId::dummy(),
                delta: MouseScrollDelta::LineDelta(0.0, 1.0),
                phase: TouchPhase::Moved,
            },
        }
    }
}
