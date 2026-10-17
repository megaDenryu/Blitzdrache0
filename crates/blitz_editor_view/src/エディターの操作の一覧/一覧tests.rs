//! エディターの操作の一覧の試験。同じ操作を2つの行に宣言していないことと、同じキーの組み合わせを2つの行の近道にしていないことと、表記が修飾キーを Ctrl・Shift・Alt の順で前に付けることを確かめる。

use egui::{Key, Modifiers};

use super::エディターの操作の一覧;
use crate::{キーの読み方, パネルの操作, パネルの種類, メニューの見出し, 画面から求めた操作, 近道のキー};

#[test]
fn 同じ操作を2つの行に宣言していない() {
    for (位置, 宣言) in エディターの操作の一覧.iter().enumerate() {
        let 重なり = エディターの操作の一覧.iter().skip(位置 + 1).find(|後の宣言| 後の宣言.操作() == 宣言.操作());
        assert_eq!(重なり, None, "{:?} を2つの行に宣言した", 宣言.操作());
    }
}

#[test]
fn 同じキーの組み合わせを2つの行の近道にしていない() {
    let 全部の近道: Vec<近道のキー> = エディターの操作の一覧.iter().flat_map(|宣言| 宣言.近道().並べる()).collect();
    for (位置, キー) in 全部の近道.iter().enumerate() {
        assert!(!全部の近道[位置 + 1..].contains(キー), "{} を2つの行の近道にした", キー.表記());
    }
}

#[test]
fn 表記は修飾キーをctrlとshiftとaltの順で前に付ける() {
    let 名前を付けて保存 = 近道のキー::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S, キーの読み方::文字で読む);
    assert_eq!(名前を付けて保存.表記(), "Ctrl+Shift+S");
    assert_eq!(近道のキー::new(Modifiers::ALT, Key::F4, キーの読み方::OSが受け持つ).表記(), "Alt+F4");
    assert_eq!(近道のキー::new(Modifiers::NONE, Key::OpenBracket, キーの読み方::文字で読む).表記(), "[");
}

// 参照: 説明書「2.6 パネルを置き直す」(「表示」の「パネル」には、パネルの種類の全部を並べ、種類ごとに開く行を1つずつ置く)
#[test]
fn 表示のパネルの行はパネルの種類の全部を並びの順に開く() {
    let 開く行 = エディターの操作の一覧.iter().filter_map(|宣言| match 宣言.操作() {
        画面から求めた操作::パネル(パネルの操作::開く(種類)) => Some((種類, 宣言.見出し())),
        _ => None,
    });
    let 期待 = パネルの種類::全部.into_iter().map(|種類| (種類, メニューの見出し::表示));
    assert_eq!(開く行.collect::<Vec<_>>(), 期待.collect::<Vec<_>>());
}
