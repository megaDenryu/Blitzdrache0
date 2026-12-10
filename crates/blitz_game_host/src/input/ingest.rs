//! winitの`WindowEvent`を`入力状態`へ反映する。カーソル座標のf64→f32変換は
//! winitの`PhysicalPosition::cast`（境界向けの安全な変換API）を使い、asキャストを避ける。
//! OSが知らせるカーソルの横と縦の組を`提示画像の中のカーソルの位置`へ包むのは、この取り込みの境界だけである。
//! 包むときに、渡された原点(描く範囲の左上の物理画素)を引き、原点から測った位置にする。ドラッグの差分は原点を引く前の位置どうしで取るため、原点が動いても差分は変わらない。

use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use super::{キーの操作, 入力状態};
use blitz_render::{提示画像の中のカーソルの位置, 提示画像の中の物理画素の位置};

/// PixelDelta(トラックパッド等)を1行相当のホイール量へ換算する係数。
const ピクセルあたりの行相当: f32 = 20.0;

pub(super) fn winitイベントを入力状態へ反映する(状態: &mut 入力状態, event: &WindowEvent, 原点: 提示画像の中の物理画素の位置) {
    match event {
        WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => apply左ボタン(状態, *state),
        WindowEvent::MouseInput { state, button: MouseButton::Right, .. } => 状態.右ボタン押下中 = *state == ElementState::Pressed,
        WindowEvent::CursorMoved { position, .. } => applyカーソル移動(状態, *position, 原点),
        WindowEvent::MouseWheel { delta, .. } => applyホイール(状態, delta),
        WindowEvent::KeyboardInput { event, .. } => applyキー入力(状態, event),
        _ => {}
    }
}

fn apply左ボタン(状態: &mut 入力状態, state: ElementState) {
    状態.左ボタン押下中 = state == ElementState::Pressed;
    if !状態.左ボタン押下中 {
        状態.直前カーソル位置 = None;
    }
}

pub(super) fn applyカーソル移動(状態: &mut 入力状態, 位置: PhysicalPosition<f64>, 原点: 提示画像の中の物理画素の位置) {
    let 位置f32 = 位置.cast::<f32>();
    let 原点から測った位置 = PhysicalPosition::new(位置.x - f64::from(原点.横()), 位置.y - f64::from(原点.縦())).cast::<f32>();
    状態.現在カーソル位置 = Some(提示画像の中のカーソルの位置::左上の角().横の位置を置き換える(原点から測った位置.x).縦の位置を置き換える(原点から測った位置.y));
    if !状態.左ボタン押下中 {
        状態.直前カーソル位置 = Some((位置f32.x, 位置f32.y));
        return;
    }
    if let Some((前x, 前y)) = 状態.直前カーソル位置 {
        状態.ドラッグ蓄積.0 += 位置f32.x - 前x;
        状態.ドラッグ蓄積.1 += 位置f32.y - 前y;
    }
    状態.直前カーソル位置 = Some((位置f32.x, 位置f32.y));
}

fn applyホイール(状態: &mut 入力状態, delta: &MouseScrollDelta) {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => 状態.ホイール蓄積 += y,
        MouseScrollDelta::PixelDelta(位置) => {
            状態.ホイール蓄積 += 位置.cast::<f32>().y / ピクセルあたりの行相当;
        }
    }
}

// 人がキーを操作したときのイベントをキーの操作にし、台本が与えるキーの操作と同じ道で反映する。
fn applyキー入力(状態: &mut 入力状態, event: &KeyEvent) {
    let PhysicalKey::Code(コード) = event.physical_key else {
        return;
    };
    let 操作 = if event.state == ElementState::Pressed { キーの操作::押す(コード) } else { キーの操作::離す(コード) };
    applyキーの操作(状態, 操作);
}

pub(super) fn applyキーの操作(状態: &mut 入力状態, 操作: キーの操作) {
    let (コード, 押下中) = match 操作 {
        キーの操作::押す(コード) => (コード, true),
        キーの操作::離す(コード) => (コード, false),
    };
    match コード {
        KeyCode::KeyA => 状態.a押下中 = 押下中,
        KeyCode::KeyD => 状態.d押下中 = 押下中,
        KeyCode::KeyW => 状態.w押下中 = 押下中,
        KeyCode::KeyS => 状態.s押下中 = 押下中,
        KeyCode::KeyQ => 状態.q押下中 = 押下中,
        KeyCode::KeyE => 状態.e押下中 = 押下中,
        カメラが読まないコード => 状態.ゲーム操作のキー.applyキーコード(カメラが読まないコード, 押下中),
    }
}
