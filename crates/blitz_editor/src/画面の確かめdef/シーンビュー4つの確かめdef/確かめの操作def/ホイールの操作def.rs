//! ホイールの操作: シーンビュー4つの確かめの操作が、平行投影のシーンビューの矩形の上でホイールを奥へ1目盛り回す操作。
//! 人の入力と同じ経路を通すため、カーソルを矩形の中心へ動かす出来事とホイールの出来事を、エディターのウィンドウの出来事の受け取りへ渡す。シーンビューのカメラを直接書き換える口で代えると、ホイールの配線が確かめられない。
//! 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.6」の U5a2b の行

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::シーンビューの番号;
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, MouseScrollDelta, TouchPhase, WindowEvent};

use super::super::フレームの観測def::開いているシーンビューの様子;

/// ホイールの操作とは、ホイールを回すシーンビューの番号と、そのシーンビューの矩形の中心のウインドウの中の物理画素の位置の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ホイールの操作 {
    番号: シーンビューの番号,
    カーソル: PhysicalPosition<f64>,
}

impl M不変Data for ホイールの操作 {}
impl MValueObject for ホイールの操作 {}

impl ホイールの操作 {
    /// シーンビューの様子が持つ矩形の中心から作る。そのフレームの矩形が無ければ無い。
    pub(super) fn from様子(様子: &開いているシーンビューの様子) -> Option<Self> {
        let 矩形 = 様子.置いた()?.矩形()?;
        let (横, 縦) = (矩形.原点().横() + 矩形.寸法().幅() / 2, 矩形.原点().縦() + 矩形.寸法().高さ() / 2);
        Some(Self {
            番号: 様子.番号(),
            カーソル: PhysicalPosition::new(f64::from(横), f64::from(縦)),
        })
    }

    /// ホイールを回すシーンビューの番号。
    pub(crate) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    /// 人が矩形の中へカーソルを動かしてホイールを奥へ1目盛り回したときにウィンドウが受ける出来事の並び。装置の識別子は winit が試験用に答える値である。
    pub(crate) fn toウィンドウの出来事(&self) -> [WindowEvent; 2] {
        let 装置 = DeviceId::dummy();
        [
            WindowEvent::CursorMoved {
                device_id: 装置, position: self.カーソル
            },
            WindowEvent::MouseWheel {
                device_id: 装置,
                delta: MouseScrollDelta::LineDelta(0.0, 1.0),
                phase: TouchPhase::Moved,
            },
        ]
    }
}
