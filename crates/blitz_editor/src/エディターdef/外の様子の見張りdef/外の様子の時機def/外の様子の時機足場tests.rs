//! 外の様子の時機の足場テスト: フォーカスを得たらすぐ調べ、前にあるあいだ2秒ごとに調べ、前にないあいだは調べないことと、待ち方へ次に調べる時刻が足されることを動かして見る。見終えたら消す。

use std::time::{Duration, Instant};

use winit::event_loop::ControlFlow;

use super::外の様子の時機;

#[test]
fn 前にあるなら開いた直後にすぐ調べ調べた後は2秒後まで調べない() {
    let 今 = Instant::now();
    let mut 時機 = 外の様子の時機::from前にあるか(true, 今);
    assert!(時機.調べる時か(今));
    時機.on調べた(今);
    assert!(!時機.調べる時か(今 + Duration::from_millis(1999)));
    assert!(時機.調べる時か(今 + Duration::from_secs(2)));
}

#[test]
fn 前にないあいだは調べず待ち方も変えない() {
    let 今 = Instant::now();
    let 時機 = 外の様子の時機::from前にあるか(false, 今);
    assert!(!時機.調べる時か(今 + Duration::from_secs(60)));
    assert_eq!(時機.待ち方へ足す(ControlFlow::Wait), ControlFlow::Wait);
}

#[test]
fn フォーカスを得るとすぐ調べ失うと調べない() {
    let 今 = Instant::now();
    let mut 時機 = 外の様子の時機::from前にあるか(false, 今);
    時機.onフォーカスが変わった(true, 今);
    assert!(時機.調べる時か(今));
    時機.onフォーカスが変わった(false, 今);
    assert!(!時機.調べる時か(今 + Duration::from_secs(60)));
}

#[test]
fn 待ち方には次に調べる時刻が足され描く時刻が早ければそのままになる() {
    let 今 = Instant::now();
    let mut 時機 = 外の様子の時機::from前にあるか(true, 今);
    時機.on調べた(今);
    let 調べる時刻 = 今 + Duration::from_secs(2);
    assert_eq!(時機.待ち方へ足す(ControlFlow::Wait), ControlFlow::WaitUntil(調べる時刻));
    assert_eq!(時機.待ち方へ足す(ControlFlow::WaitUntil(今 + Duration::from_secs(5))), ControlFlow::WaitUntil(調べる時刻));
    assert_eq!(時機.待ち方へ足す(ControlFlow::WaitUntil(今 + Duration::from_secs(1))), ControlFlow::WaitUntil(今 + Duration::from_secs(1)));
}
