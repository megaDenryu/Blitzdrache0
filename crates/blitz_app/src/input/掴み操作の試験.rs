//! 掴み操作が、右ボタンを押しているあいだだけ、取り込みの境界で包んだ提示画像の中のカーソルの位置を返すことを確かめる。
//! winitのイベントを組み立てずに取り込みの工程を直に呼ぶのは、イベントが要る装置の識別子を安全なコードで作れないためである。

use winit::dpi::PhysicalPosition;
use winit::event::ElementState;

use super::{ingest, カメラ操作の適用の方式, 入力状態};
use blitz_render::提示画像の中のカーソルの位置;

fn カーソルを動かした入力状態() -> 入力状態 {
    let mut 状態 = 入力状態::生成する(カメラ操作の適用の方式::対話入力を適用する);
    ingest::カーソル移動を反映する(&mut 状態, PhysicalPosition::new(110.5, 70.25));
    状態
}

#[test]
fn 右ボタンを押しているあいだだけ提示画像の中のカーソルの位置を返す() {
    let mut 状態 = カーソルを動かした入力状態();
    assert_eq!(状態.掴み操作(), None);

    ingest::右ボタンを反映する(&mut 状態, ElementState::Pressed);
    assert_eq!(状態.掴み操作(), Some(提示画像の中のカーソルの位置::左上の角().横の位置を置き換える(110.5).縦の位置を置き換える(70.25)));

    ingest::右ボタンを反映する(&mut 状態, ElementState::Released);
    assert_eq!(状態.掴み操作(), None);
}

/// 反証: 掴みの条件を左ボタンや任意のボタンに広げると、カメラを回すドラッグのたびに布を掴む。
#[test]
fn 左ボタンを押しても掴まない() {
    let mut 状態 = カーソルを動かした入力状態();

    ingest::左ボタンを反映する(&mut 状態, ElementState::Pressed);

    assert_eq!(状態.掴み操作(), None);
}

#[test]
fn カーソルが一度も届いていなければ右ボタンを押しても掴まない() {
    let mut 状態 = 入力状態::生成する(カメラ操作の適用の方式::対話入力を適用する);

    ingest::右ボタンを反映する(&mut 状態, ElementState::Pressed);

    assert_eq!(状態.掴み操作(), None);
}
