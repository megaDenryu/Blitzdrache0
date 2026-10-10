//! シーンビューの出来事の分け方: 今の修飾キーの状態と、押しているマウスのボタンごとに押した時点で決めた役目を持ち、winit のウィンドウの出来事をシーンビューのイベントへ分ける状態。
//! 呼ばれるのは出来事が届くたびに1回である。マウスのボタンの役目は、押した時点で Alt を押していたかで決まる。Alt を押しながら左で注視点のまわりを回し、中で平行に動かし、右で寄る・離れる(Unity と同じ)。
//! Alt を押しながら押した左ボタンは視点のボタンとして分けるため、筆・道路・建物の選択には届かない。
//! 放したボタンの役目は、放した時点の Alt でなく、押した時点に決めた役目を返す。Alt を先に放してからボタンを放しても、始めたドラッグを終えるためである。

use winit::event::{ElementState, MouseButton, WindowEvent};

use super::{シーンビューのイベント, 修飾キーの状態, 押したボタン};
use crate::シーンビューdef::シーンビューのカメラdef::視点のドラッグ;

/// シーンビューの出来事の分け方とは、今の修飾キーの状態と、押している左・中・右のボタンに押した時点で割り当てた役目の組のことである。出来事のたびにその場で書き換える作業の状態であり、設計解釈マーカーを付けない。
pub(crate) struct シーンビューの出来事の分け方 {
    修飾キー: 修飾キーの状態,
    左ボタンの役目: Option<押したボタン>, // 押してから放すまで在る
    中ボタンの役目: Option<押したボタン>, // 押してから放すまで在る
    右ボタンの役目: Option<押したボタン>, // 押してから放すまで在る
}

impl シーンビューの出来事の分け方 {
    /// 修飾キーもボタンも押していない分け方。
    pub(crate) fn empty() -> Self {
        Self {
            修飾キー: 修飾キーの状態::empty(),
            左ボタンの役目: None,
            中ボタンの役目: None,
            右ボタンの役目: None,
        }
    }

    /// 今の修飾キーの状態。移動キーの押し下げを書き留めるかを決めるために読む。
    pub(crate) fn 修飾キーの状態(&self) -> 修飾キーの状態 {
        self.修飾キー
    }

    /// ウィンドウの出来事をシーンビューのイベントへ分ける。修飾キーの変化なら状態を書き換え、ボタンの押し下げなら役目を割り当て、放したならその役目を外して返す。
    pub(crate) fn 出来事を判定する<'出来事>(&mut self, ウィンドウの出来事: &'出来事 WindowEvent) -> シーンビューのイベント<'出来事> {
        match ウィンドウの出来事 {
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => シーンビューのイベント::ボタンの押し下げ(self.押したボタンに役目を割り当てる(*button)),
            WindowEvent::MouseInput { state: ElementState::Released, button, .. } => シーンビューのイベント::ボタンを放した(self.放したボタンの役目を外す(*button)),
            WindowEvent::ModifiersChanged(修飾キー) => {
                self.修飾キー = 修飾キーの状態::fromウィンドウの修飾キー(修飾キー.state());
                シーンビューのイベント::ボタンでない出来事を判定する(ウィンドウの出来事)
            }
            _ => シーンビューのイベント::ボタンでない出来事を判定する(ウィンドウの出来事),
        }
    }

    fn 押したボタンに役目を割り当てる(&mut self, ボタン: MouseButton) -> 押したボタン {
        let 役目 = ボタンの役目を判定する(ボタン, self.修飾キー.altを押しているか());
        if let Some(置き場) = self.役目の置き場(ボタン) {
            *置き場 = Some(役目);
        }
        役目
    }

    // 押した時点で割り当てた役目を外して返す。押したことが届かなかったボタン(ウィンドウの外で押したボタン)は、今の修飾キーで役目を決める。
    fn 放したボタンの役目を外す(&mut self, ボタン: MouseButton) -> 押したボタン {
        let 割り当てた役目 = self.役目の置き場(ボタン).and_then(Option::take);
        割り当てた役目.unwrap_or_else(|| ボタンの役目を判定する(ボタン, self.修飾キー.altを押しているか()))
    }

    fn 役目の置き場(&mut self, ボタン: MouseButton) -> Option<&mut Option<押したボタン>> {
        match ボタン {
            MouseButton::Left => Some(&mut self.左ボタンの役目),
            MouseButton::Middle => Some(&mut self.中ボタンの役目),
            MouseButton::Right => Some(&mut self.右ボタンの役目),
            MouseButton::Back | MouseButton::Forward | MouseButton::Other(_) => None,
        }
    }
}

// マウスのボタンの役目を、Alt を押しているかで決める。Alt を押していなければ、左で筆を使い、右で押した地点のまわりを回し、中で平行に動かす。
// Alt を押していれば、左で注視点のまわりを回し、中で平行に動かし、右で寄る・離れる。
fn ボタンの役目を判定する(ボタン: MouseButton, altを押しているか: bool) -> 押したボタン {
    match (ボタン, altを押しているか) {
        (MouseButton::Left, false) => 押したボタン::左,
        (MouseButton::Left, true) => 押したボタン::視点(視点のドラッグ::注視点のまわりを回す),
        (MouseButton::Right, false) => 押したボタン::視点(視点のドラッグ::押した地点のまわりを回す),
        (MouseButton::Right, true) => 押したボタン::視点(視点のドラッグ::寄る),
        (MouseButton::Middle, _) => 押したボタン::視点(視点のドラッグ::平行に動かす),
        (MouseButton::Back | MouseButton::Forward | MouseButton::Other(_), _) => 押したボタン::ほか,
    }
}

#[cfg(test)]
#[path = "出来事の分け方def/出来事の分け方tests.rs"]
mod 出来事の分け方tests;
