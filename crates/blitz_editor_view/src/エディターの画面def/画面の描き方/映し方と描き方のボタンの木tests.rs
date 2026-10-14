//! 映し方と描き方のボタンの配線の試験: 画面を実際に描いてボタンを押し、押したボタンの操作がそのシーンビューの番号の操作として層6へ渡ることと、押せないボタンは押しても操作を出さないことを、レンダラー無しで確かめる。ボタンの見た目(押せない表示の値と説明)は `映し方と描き方のボタンdef` の試験が確かめる。
#![allow(clippy::expect_used)]

use std::time::Instant;

use blitz_display::表示の据え付けdef::{UIへ描く画面, 再描画の要求};
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, epaint::ClippedShape, vec2};

use super::super::履歴のボタンtests::{何も置かない道具, 試験の画面};
use super::super::{エディターの画面, 画面の操作};
use crate::{シーンビューの描き方Kind, シーンビューの映し方Kind, シーンビューの番号, 操作の表示に使う値, 映し方と描き方のボタンの表示, 映し方と描き方を選ぶ操作};

struct 描いた結果 {
    操作の列: Vec<画面の操作<()>>,
    要求: 再描画の要求,
    図形: Vec<ClippedShape>,
}

// 最初のシーンビューのボタンの表示を渡した画面。
fn 表示を渡した画面(表示: 映し方と描き方のボタンの表示) -> エディターの画面<何も置かない道具> {
    let mut 画面 = 試験の画面();
    画面.描く前に時刻と操作の表示に使う値を受ける(Instant::now(), 操作の表示に使う値::何も選んでいない値().with映し方と描き方のボタンの表示(シーンビューの番号::最初の, 表示));
    画面
}

fn 描く(画面: &mut エディターの画面<何も置かない道具>, 本体: &egui::Context, 出来事: Vec<Event>) -> 描いた結果 {
    let 入力 = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))),
        events: 出来事,
        ..RawInput::default()
    };
    let mut 応答 = None;
    let 出力 = 本体.run(入力, |本体| 応答 = Some(画面.to借りた資源で描く画面(&()).uiを描く(本体)));
    let 応答 = 応答.expect("画面を1回は描く");
    描いた結果 {
        要求: 応答.再描画の要求(),
        操作の列: 応答.into操作(),
        図形: 出力.shapes,
    }
}

fn 文字の中心(図形: &Shape, 文言: &str) -> Option<Pos2> {
    match 図形 {
        Shape::Text(文字) if 文字.galley.text() == 文言 => Some(文字.visual_bounding_rect().center()),
        Shape::Vec(中身) => 中身.iter().find_map(|図形| 文字の中心(図形, 文言)),
        _ => None,
    }
}

fn 文字を描いたか(結果: &描いた結果, 文言: &str) -> bool {
    結果.図形.iter().any(|切り抜き| 文字の中心(&切り抜き.shape, 文言).is_some())
}

// 配置が落ち着くまで描いてから、文言のボタンの上でマウスを押して放し、放したフレームの結果を返す。
fn 文言のボタンを押す(画面: &mut エディターの画面<何も置かない道具>, 文言: &str) -> 描いた結果 {
    let 本体 = egui::Context::default();
    for _ in 0..3 {
        let _ = 描く(画面, &本体, Vec::new());
    }
    let 位置 = 描く(画面, &本体, Vec::new()).図形.iter().find_map(|切り抜き| 文字の中心(&切り抜き.shape, 文言)).expect("ボタンの文字が描かれている");
    let ボタンの出来事 = |押した| Event::PointerButton {
        pos: 位置,
        button: PointerButton::Primary,
        pressed: 押した,
        modifiers: Modifiers::NONE,
    };
    let _ = 描く(画面, &本体, vec![Event::PointerMoved(位置), ボタンの出来事(true)]);
    描く(画面, &本体, vec![ボタンの出来事(false)])
}

fn 押されたボタンの操作(結果: &描いた結果) -> Vec<(シーンビューの番号, 映し方と描き方を選ぶ操作)> {
    結果
        .操作の列
        .iter()
        .filter_map(|操作| {
            if let 画面の操作::映し方と描き方のボタンを押した(番号, 操作) = 操作 {
                Some((*番号, *操作))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn 押せるボタンを押すとそのシーンビューの番号の操作が出て直ちに描き直す() {
    let mut 画面 = 表示を渡した画面(映し方と描き方のボタンの表示::new(シーンビューの映し方Kind::透視投影, シーンビューの描き方Kind::完全な描き方, false));

    let 結果 = 文言のボタンを押す(&mut 画面, "平行");

    let 平行にする = 映し方と描き方を選ぶ操作::映し方を選ぶ(シーンビューの映し方Kind::平行投影);
    assert_eq!(押されたボタンの操作(&結果), vec![(シーンビューの番号::最初の, 平行にする)]);
    assert_eq!(結果.要求, 再描画の要求::直ちに);
    let _ = 画面.apply操作の列(結果.操作の列);
    assert_eq!(画面.映し方と描き方を選ぶ操作を渡す(シーンビューの番号::最初の), vec![平行にする], "押した操作が、その番号のシーンビューへ渡る");
}

#[test]
fn 押せない完全を押しても操作は出ない() {
    let mut 画面 = 表示を渡した画面(映し方と描き方のボタンの表示::new(シーンビューの映し方Kind::平行投影, シーンビューの描き方Kind::簡単な描き方, false));

    let 結果 = 文言のボタンを押す(&mut 画面, "完全");

    assert_eq!(押されたボタンの操作(&結果), Vec::new(), "平行投影で完全な描き方を選べない間は、完全のボタンは操作を出さない");
}

#[test]
fn 表示を渡していないシーンビューにはボタンが出ない() {
    let mut 画面 = 試験の画面();
    let 本体 = egui::Context::default();
    for _ in 0..3 {
        let _ = 描く(&mut 画面, &本体, Vec::new());
    }
    assert!(!文字を描いたか(&描く(&mut 画面, &本体, Vec::new()), "平行"), "層6が表示を渡していないシーンビューには、映し方と描き方のボタンを出さない");
}
