//! シーンビューのイベント: winit のウィンドウの出来事を、シーンビューが読む種類へ1度だけ分けた値。
//!
//! 1つの出来事について、どの種類かを読むのはこの型の `分類する` の1か所であり、カメラの操作・欄への入力・寸法の変更の判定はどれも分けた後の値を読む。
//! 層4が winit を知らないため、分けた値を層4の `シーンビューが受け取りうる入力` へ写すのもこの型である。
//! winit の出来事の列挙は版を上げると選択肢が増えうるため、知らない出来事は `読まない出来事` へ分ける。カーソルの位置にならない位置(有限でない位置)を知らせたカーソルの移動も `読まない出来事` へ分ける。
//! シフトキーの変化は、筆が押し当てるたびに削るか盛るかを決めるために読む。欄の焦点に関係なく読むため、入力でない出来事として扱う。
//! ウィンドウがフォーカスを失ったことは、押している移動キーを全部放したとみなすために読む。フォーカスを失った後の放したキーは届かないためである。
//! `シーンビューのイベント` は出来事の中身(ホイールの差分とキーの出来事)を借りて持つため、設計解釈マーカーを付けない(`M不変データ` は参照を持たない)。

#[path = "シーンビューのイベントの定義/カメラの操作意図への写し.rs"]
mod カメラの操作意図への写し;
#[path = "シーンビューのイベントの定義/移動キーの出来事への写し.rs"]
mod 移動キーの出来事への写し;

use blitz_chunk_editing_view::シフトキーの状態;
use blitz_design::{M不変データ, M値オブジェクト};
use blitz_editor_view::シーンビューが受け取りうる入力;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key, NamedKey};

use super::ウィンドウの中のカーソルの位置;
use super::シーンビューのカメラの定義::視点のドラッグ;

/// 押したボタンとは、マウスのボタンが、筆に使う左ボタンか、視点を動かすボタン(右で回し、中で平行に動かす)か、どちらでもないボタンかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 押したボタン {
    左,
    視点(視点のドラッグ),
    ほか,
}

impl M不変データ for 押したボタン {}
impl M値オブジェクト for 押したボタン {}

/// シーンビューのイベントとは、カーソルの移動・ボタンの押し下げ・ボタンを放した・ホイール・キー・シフトキーの変化・フォーカスを失った・寸法か倍率の変更・読まない出来事のどれに当たるかの区別のことである。
pub(crate) enum シーンビューのイベント<'出来事> {
    カーソルの移動(ウィンドウの中のカーソルの位置),
    ボタンの押し下げ(押したボタン),
    ボタンを放した(押したボタン),
    ホイール(&'出来事 MouseScrollDelta),
    キー(&'出来事 KeyEvent),
    シフトキーの変化(シフトキーの状態),
    フォーカスを失った,
    寸法か倍率の変更,
    読まない出来事,
}

impl<'出来事> シーンビューのイベント<'出来事> {
    /// ウィンドウの出来事を、シーンビューが読む種類へ分ける。
    pub(crate) fn 分類する(ウィンドウの出来事: &'出来事 WindowEvent) -> Self {
        match ウィンドウの出来事 {
            WindowEvent::CursorMoved { position, .. } => ウィンドウの中のカーソルの位置::winitの位置から作る(*position).map_or(Self::読まない出来事, Self::カーソルの移動),
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => Self::ボタンの押し下げ(ボタンを分ける(*button)),
            WindowEvent::MouseInput { state: ElementState::Released, button, .. } => Self::ボタンを放した(ボタンを分ける(*button)),
            WindowEvent::ModifiersChanged(修飾キー) => Self::シフトキーの変化(if 修飾キー.state().shift_key() {
                シフトキーの状態::押している
            } else {
                シフトキーの状態::押していない
            }),
            WindowEvent::MouseWheel { delta, .. } => Self::ホイール(delta),
            WindowEvent::KeyboardInput { event, .. } => Self::キー(event),
            WindowEvent::Focused(false) => Self::フォーカスを失った,
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => Self::寸法か倍率の変更,
            _ => Self::読まない出来事,
        }
    }

    /// 層4が欄のどの許可で通すかを決めるための、入力の種類。
    pub(crate) fn 入力の種類(&self) -> シーンビューが受け取りうる入力 {
        match self {
            Self::カーソルの移動(_) => シーンビューが受け取りうる入力::ポインタの移動,
            Self::ボタンの押し下げ(_) | Self::ボタンを放した(_) | Self::ホイール(_) => シーンビューが受け取りうる入力::ポインタのボタンかホイール,
            Self::キー(_) => シーンビューが受け取りうる入力::キーの入力,
            Self::シフトキーの変化(_) | Self::フォーカスを失った | Self::寸法か倍率の変更 | Self::読まない出来事 => シーンビューが受け取りうる入力::入力でない出来事,
        }
    }

    /// Esc キーの押し下げか。筆の中止と道路の点のドラッグの中止が読む。
    pub(crate) fn エスケープキーの押し下げか(&self) -> bool {
        matches!(self, Self::キー(キー) if キー.state == ElementState::Pressed && キー.logical_key == Key::Named(NamedKey::Escape))
    }
}

// winit のマウスのボタンを、筆と視点のどちらに使うかへ分ける。右で回し、中で平行に動かす(操作と保存の約束の操作の対応表)。
fn ボタンを分ける(ボタン: MouseButton) -> 押したボタン {
    match ボタン {
        MouseButton::Left => 押したボタン::左,
        MouseButton::Right => 押したボタン::視点(視点のドラッグ::回す),
        MouseButton::Middle => 押したボタン::視点(視点のドラッグ::平行に動かす),
        MouseButton::Back | MouseButton::Forward | MouseButton::Other(_) => 押したボタン::ほか,
    }
}
