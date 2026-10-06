//! シーンビューが読む出来事: winit のウィンドウの出来事を、シーンビューが読む種類へ1度だけ分けた値。
//!
//! 1つの出来事について、どの種類かを読むのはこの型の `分類する` の1か所であり、カメラの操作・欄への入力・寸法の変更の判定はどれも分けた後の値を読む。
//! 層4が winit を知らないため、分けた値を層4の `シーンビューが受け取りうる入力` へ写すのもこの型である。
//! winit の出来事の列挙は版を上げると選択肢が増えうるため、知らない出来事は `読まない出来事` へ分ける。
//! 出来事の中身(ホイールの差分とキーの出来事)を借りて持つため、設計解釈マーカーを付けない(`M不変データ` は参照を持たない)。

use blitz_editor_view::シーンビューが受け取りうる入力;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};

use super::ウィンドウの中のカーソルの位置;

/// シーンビューが読む出来事とは、カーソルの移動・左ボタンの押し下げ・左ボタンを放した・ほかのボタン・ホイール・キー・寸法か倍率の変更・読まない出来事のどれに当たるかの区別のことである。
pub(crate) enum シーンビューが読む出来事<'出来事> {
    カーソルの移動(ウィンドウの中のカーソルの位置),
    左ボタンの押し下げ,
    左ボタンを放した,
    ほかのボタン,
    ホイール(&'出来事 MouseScrollDelta),
    キー(&'出来事 KeyEvent),
    寸法か倍率の変更,
    読まない出来事,
}

impl<'出来事> シーンビューが読む出来事<'出来事> {
    /// ウィンドウの出来事を、シーンビューが読む種類へ分ける。
    pub(crate) fn 分類する(ウィンドウの出来事: &'出来事 WindowEvent) -> Self {
        match ウィンドウの出来事 {
            WindowEvent::CursorMoved { position, .. } => Self::カーソルの移動(ウィンドウの中のカーソルの位置::winitの位置から作る(*position)),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => Self::左ボタンの押し下げ,
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => Self::左ボタンを放した,
            WindowEvent::MouseInput { .. } => Self::ほかのボタン,
            WindowEvent::MouseWheel { delta, .. } => Self::ホイール(delta),
            WindowEvent::KeyboardInput { event, .. } => Self::キー(event),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => Self::寸法か倍率の変更,
            _ => Self::読まない出来事,
        }
    }

    /// 層4が欄のどの許可で通すかを決めるための、入力の種類。
    pub(crate) fn 入力の種類(&self) -> シーンビューが受け取りうる入力 {
        match self {
            Self::カーソルの移動(_) => シーンビューが受け取りうる入力::ポインタの移動,
            Self::左ボタンの押し下げ | Self::左ボタンを放した | Self::ほかのボタン | Self::ホイール(_) => シーンビューが受け取りうる入力::ポインタのボタンかホイール,
            Self::キー(_) => シーンビューが受け取りうる入力::キーの入力,
            Self::寸法か倍率の変更 | Self::読まない出来事 => シーンビューが受け取りうる入力::入力でない出来事,
        }
    }
}
