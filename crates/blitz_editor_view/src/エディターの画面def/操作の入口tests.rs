//! 操作の入口の試験: ヘルプの Esc が表だけを閉じ、プルダウンの Esc を入力へ残す。
use super::{エディターの画面, 履歴のボタンtests::何も置かない道具};
use crate::押された順の画面から求めた操作の列def::押された順の画面から求めた操作の列;
use blitz_display::表示の据え付けdef::UIへ描く画面;
use egui::{Event, Key, Modifiers, RawInput};

fn キーの押し下げ(キー: Key, 修飾キー: Modifiers) -> Event {
    Event::Key {
        key: キー,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: 修飾キー,
    }
}

#[test]
fn 表を出しているあいだのescは表だけを閉じる() {
    let mut 画面 = エディターの画面::new(何も置かない道具);
    画面.操作の一覧を出す();
    let 本体 = egui::Context::default();
    let mut 応答の操作 = Vec::new();
    let 入力 = RawInput {
        events: vec![キーの押し下げ(Key::Escape, Modifiers::NONE), キーの押し下げ(Key::S, Modifiers::COMMAND)],
        ..RawInput::default()
    };
    let _ = 本体.run(入力, |本体| {
        応答の操作 = 画面.to借りた資源で描く画面(&()).uiを描く(本体).into操作();
    });
    assert!(画面.apply操作の列(応答の操作).is_empty());
    assert!(!画面.操作の一覧を出しているか());
}

#[test]
fn プルダウンが開いているあいだのescは入力へ残す() {
    let 本体 = egui::Context::default();
    egui::Popup::open_id(&本体, egui::Id::new("試験のプルダウン"));
    let mut 列 = 押された順の画面から求めた操作の列::empty();
    let 入力 = RawInput {
        events: vec![キーの押し下げ(Key::Escape, Modifiers::NONE)],
        ..RawInput::default()
    };
    let _ = 本体.run(入力, |本体| {
        列.この描画のキーを積む(本体, true);
        assert!(本体.input(|入力| 入力.events.iter().any(|出来事| matches!(出来事, Event::Key { key: Key::Escape, .. }))));
    });
    assert!(列.渡す().is_empty());
}

#[test]
fn 表を閉じるキーは最後の描画まで残して適用の後で消す() {
    let 本体 = egui::Context::default();
    let mut 列 = 押された順の画面から求めた操作の列::empty();
    let 入力 = RawInput {
        events: vec![キーの押し下げ(Key::Escape, Modifiers::NONE)],
        ..RawInput::default()
    };
    let _ = 本体.run(入力, |本体| 列.操作の一覧を閉じるキーを積む(本体));
    let _ = 本体.run(RawInput::default(), |本体| 列.操作の一覧を閉じるキーを積む(本体));
    assert!(列.操作の一覧を閉じるキーを受けたか());
    assert!(列.渡す().is_empty());
    assert!(!列.操作の一覧を閉じるキーを受けたか());
}
