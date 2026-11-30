//! ホイールの操作とは、シーンビュー4つの自動テストの操作のうち、平行投影のシーンビューの矩形の上でホイールを奥へ1目盛り回す操作のことである。
//! 人の入力と同じ経路を通すため、ホイールの出来事をエディターのウィンドウの出来事の受け取りへ渡す。シーンビューのカメラを直接書き換えるメソッドで代えると、ホイールの配線が確かめられない。
//! ポインタとホイールは、1つ前の描画でポインタが欄の上にあったときだけシーンビューへ流れる。そのため、カーソルを矩形の上へ置く出来事は、手順の表の1つ前の手順が別の描画で流す。この操作はそのカーソルがウインドウを出た出来事までを流す。
//! 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.6」の U5a2b の行

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::シーンビューの番号;
use winit::event::{DeviceId, MouseScrollDelta, TouchPhase, WindowEvent};

use super::super::フレームの観測def::開いているシーンビューの様子;
use super::カーソルを置く操作;

/// ホイールの操作とは、ホイールを回すシーンビューの番号のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ホイールの操作 {
    番号: シーンビューの番号,
}

impl M不変Data for ホイールの操作 {}
impl MValueObject for ホイールの操作 {}

impl ホイールの操作 {
    /// ホイールを回すシーンビューの様子から作る。
    pub(super) fn from様子(様子: &開いているシーンビューの様子) -> Self {
        Self { 番号: 様子.番号() }
    }

    /// ホイールを回すシーンビューの番号。
    pub(crate) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    /// 人が矩形の上でホイールを奥へ1目盛り回してからカーソルがウインドウを出たときにウィンドウが受ける出来事の並び。装置の識別子は winit がテスト用に答える値である。
    pub(crate) fn toウインドウの出来事(&self) -> [WindowEvent; 2] {
        [
            WindowEvent::MouseWheel {
                device_id: DeviceId::dummy(),
                delta: MouseScrollDelta::LineDelta(0.0, 1.0),
                phase: TouchPhase::Moved,
            },
            カーソルを置く操作::toカーソルがウインドウを出た出来事(),
        ]
    }
}
