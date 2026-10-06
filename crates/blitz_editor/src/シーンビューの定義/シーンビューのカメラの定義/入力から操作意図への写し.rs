//! 入力から操作意図への写し: ホイールの差分と矢印キーの押し下げを、エンジンのカメラの操作意図へ写す純粋な計算。
//! カメラの状態を読まず、入力の値だけから意図が決まるため、カメラの型のメソッドにせず自由関数で持つ。

use blitz_engine::カメラの操作意図;
use blitz_math::ラジアン;
use winit::event::{ElementState, KeyEvent, MouseScrollDelta};
use winit::keyboard::{Key, NamedKey};

/// ホイールの1目盛りが距離へ掛ける比率。手前へ1目盛りで1/1.1倍、奥へ1目盛りで1.1倍になる。
const ホイールの1目盛りが距離へ掛ける比率: f32 = 1.1;
/// 画素で量を知らせるホイールの装置で、1目盛りとみなす画素の数。
const ホイールの1目盛りとみなす画素: f64 = 100.0;
/// 矢印キーを1回押したときに回る角(度)。
const 矢印キーで回る角の度数: f32 = 5.0;

// ホイールの目盛りの数を距離の比率へ写す。行の刻みで知らせる装置と画素で知らせる装置があり、画素は100画素を1目盛りとみなす。
// OSが有限でない画素の量を知らせた出来事は、目盛りの数にできないためカメラを動かさない。
pub(super) fn ホイールの差分から寄る意図を求める(差分: &MouseScrollDelta) -> Option<カメラの操作意図> {
    let 目盛りの数 = match 差分 {
        MouseScrollDelta::LineDelta(_, 縦) => *縦,
        MouseScrollDelta::PixelDelta(位置) => blitz_math::倍精度の無次元量を単精度へ狭める(位置.y / ホイールの1目盛りとみなす画素).ok()?,
    };
    Some(カメラの操作意図 {
        距離倍率: ホイールの1目盛りが距離へ掛ける比率.powf(-目盛りの数),
        ..カメラの操作意図::無操作()
    })
}

// 押した瞬間の矢印キーだけを回る角へ写す。押しっぱなしの繰り返しも押した瞬間として届く。
pub(super) fn 矢印キーから回る意図を求める(キー: &KeyEvent) -> Option<カメラの操作意図> {
    if キー.state != ElementState::Pressed {
        return None;
    }
    let (ヨー度, ピッチ度) = match キー.logical_key {
        Key::Named(NamedKey::ArrowLeft) => (-矢印キーで回る角の度数, 0.0),
        Key::Named(NamedKey::ArrowRight) => (矢印キーで回る角の度数, 0.0),
        Key::Named(NamedKey::ArrowUp) => (0.0, 矢印キーで回る角の度数),
        Key::Named(NamedKey::ArrowDown) => (0.0, -矢印キーで回る角の度数),
        _ => return None,
    };
    Some(カメラの操作意図 {
        ヨー差分: ラジアン::度から(ヨー度),
        ピッチ差分: ラジアン::度から(ピッチ度),
        距離倍率: 1.0,
    })
}
