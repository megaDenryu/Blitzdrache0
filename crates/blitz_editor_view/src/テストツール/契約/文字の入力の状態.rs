//! @contract @external 文字の入力の状態の契約は、egui の部品ごとの焦点の持ち方を、文字を打っている最中かの判定が今の egui のとおりに読むことを守る。egui のバージョンを上げたときに食い違いを見つける。

use crate::文字の入力の状態;

// @explain 焦点を当てた部品を1回目の描画で描き、焦点が移った2回目の描画で木を描いた後の文字の入力の状態を読む。部品は、描いて egui の反応を返す関数で描く。
fn 焦点を当てて2回描いた後に読む(mut 部品を描く: impl FnMut(&mut egui::Ui) -> egui::Response) -> 文字の入力の状態 {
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
            読んだ状態 = 文字の入力の状態::from描いた後の出力(本体);
        });
    }
    読んだ状態
}

struct 焦点を持つ部品の見本 {
    名前: &'static str,
    描く: fn(&mut egui::Ui) -> egui::Response,
    期待: 文字の入力の状態,
}

#[rustfmt::skip]
fn 焦点を持つ部品の見本一覧() -> [焦点を持つ部品の見本; 3] {
    [
        焦点を持つ部品の見本 { 名前: "文字の入力欄", 描く: |ui| ui.text_edit_singleline(&mut String::new()), 期待: 文字の入力の状態::文字か数を打っている最中 },
        焦点を持つ部品の見本 { 名前: "数の欄", 描く: |ui| ui.add(egui::DragValue::new(&mut 1.0_f32)), 期待: 文字の入力の状態::文字か数を打っている最中 },
        焦点を持つ部品の見本 { 名前: "スライダー", 描く: |ui| ui.add(egui::Slider::new(&mut 1.0_f32, 0.0..=2.0).show_value(false)), 期待: 文字の入力の状態::打っていない },
    ]
}

#[test]
fn 文字か数を打つ部品に焦点があるときだけ打っている最中と読む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 焦点を持つ部品の見本一覧() {
        let 読んだ状態 = 焦点を当てて2回描いた後に読む(見本.描く);
        if 読んだ状態 != 見本.期待 {
            失敗一覧.push(format!("見本「{}」: 期待は{:?}だが読んだ状態は{:?}", 見本.名前, 見本.期待, 読んだ状態));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}

#[test]
fn 焦点を持たない数の欄だけの描画は打っていないと読む() {
    let eguiの本体 = egui::Context::default();
    let mut 数 = 1.0_f32;
    let mut 読んだ状態 = 文字の入力の状態::文字か数を打っている最中;
    let _ = eguiの本体.run(egui::RawInput::default(), |本体| {
        let _ = egui::CentralPanel::default().show(本体, |ui| ui.add(egui::DragValue::new(&mut 数)));
        読んだ状態 = 文字の入力の状態::from描いた後の出力(本体);
    });
    assert_eq!(読んだ状態, 文字の入力の状態::打っていない);
}
