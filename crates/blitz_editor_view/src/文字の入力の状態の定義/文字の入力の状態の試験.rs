//! 文字の入力の状態の試験。文字の入力欄と、押して数を打っている数の欄がキーの焦点を持つ描画は打っている最中と読み、焦点を持たない数の欄とスライダーに焦点がある描画は打っていないと読むことを確かめる。

use super::文字の入力の状態;

// 焦点を求めた部品を1回目の描画で描き、焦点が移った2回目の描画で木を描いた後の文字の入力の状態を読む。部品は、描いて egui の反応を返す関数で描く。
fn 焦点を求めて2回描いた後に読む(mut 部品を描く: impl FnMut(&mut egui::Ui) -> egui::Response) -> 文字の入力の状態 {
    let eguiの本体 = egui::Context::default();
    let mut 読んだ状態 = 文字の入力の状態::打っていない;
    for 何回目 in 0..2 {
        let _ = eguiの本体.run(egui::RawInput::default(), |本体| {
            let _ = egui::CentralPanel::default().show(本体, |ui| {
                let 反応 = 部品を描く(ui);
                if 何回目 == 0 {
                    反応.request_focus();
                }
            });
            読んだ状態 = 文字の入力の状態::描いた後の出力から読む(本体);
        });
    }
    読んだ状態
}

#[test]
fn 文字の入力欄が焦点を持つ描画は打っている最中と読む() {
    let mut 文 = String::new();
    assert_eq!(焦点を求めて2回描いた後に読む(|ui| ui.text_edit_singleline(&mut 文)), 文字の入力の状態::文字か数を打っている最中);
}

#[test]
fn 数の欄が焦点を持ち数を打っている描画は打っている最中と読む() {
    let mut 数 = 1.0_f32;
    assert_eq!(焦点を求めて2回描いた後に読む(|ui| ui.add(egui::DragValue::new(&mut 数))), 文字の入力の状態::文字か数を打っている最中);
}

#[test]
fn スライダーが焦点を持つ描画は打っていないと読む() {
    let mut 数 = 1.0_f32;
    assert_eq!(焦点を求めて2回描いた後に読む(|ui| ui.add(egui::Slider::new(&mut 数, 0.0..=2.0).show_value(false))), 文字の入力の状態::打っていない);
}

#[test]
fn 焦点を持たない数の欄だけの描画は打っていないと読む() {
    let eguiの本体 = egui::Context::default();
    let mut 数 = 1.0_f32;
    let mut 読んだ状態 = 文字の入力の状態::文字か数を打っている最中;
    let _ = eguiの本体.run(egui::RawInput::default(), |本体| {
        let _ = egui::CentralPanel::default().show(本体, |ui| ui.add(egui::DragValue::new(&mut 数)));
        読んだ状態 = 文字の入力の状態::描いた後の出力から読む(本体);
    });
    assert_eq!(読んだ状態, 文字の入力の状態::打っていない);
}
