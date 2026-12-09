//! 会話の板(「台詞の文」の行を含む板)の並べ方を持つ。固定の幅で文を折り返し、文が3行になる高さを最低の高さにして、
//! 3行までの文では行を進めても板の大きさを変えない。4行以上の文では板を下端から上へ伸ばし、文を切らない。話者は文の上、送りは右下に置く。

use blitz_world_execution::ホストが使う名前::{ゲーム画面の板, ゲーム画面の行};

use super::板の行::render行;
use super::見た目の値::{
    台詞の送りの色, 台詞の送りの前の空きの量, 台詞の送りの文字の大きさ, 台詞の文の最低の行数, 台詞の文の文字の大きさ, 台詞の話者の文字の大きさ, 板の内側の余白, 会話の板の幅の下限,
    会話の板の幅の上限, 会話の板の幅の割合,
};

// 板が会話の板か。「台詞の文」の行を含む板を会話の板とする。
pub(super) fn is会話の板(板: &ゲーム画面の板) -> bool {
    板.行一覧().iter().any(|行| matches!(行, ゲーム画面の行::台詞の文(_)))
}

// 描く範囲の幅から、会話の板の余白の内側の幅を決める。範囲より広くはしない。
pub(super) fn calc会話の板の内側の幅(範囲: egui::Rect) -> f32 {
    let 外側の幅 = (範囲.width() * 会話の板の幅の割合).max(会話の板の幅の下限).min(会話の板の幅の上限).min(範囲.width());
    (外側の幅 - 板の内側の余白 * 2.0).max(1.0)
}

// 会話の板を、固定の幅で描く。
pub(super) fn render会話の板(ui: &mut egui::Ui, 板: &ゲーム画面の板, 内側の幅: f32) {
    ui.set_width(内側の幅);
    // 話者の行が無い会話の行でも、話者の行ぶんの高さを空け、行を進めても文の位置が動かないようにする。
    if !板.行一覧().iter().any(|行| matches!(行, ゲーム画面の行::台詞の話者(_))) {
        render話者の行(ui, None, 内側の幅);
    }
    for 行 in 板.行一覧() {
        match 行 {
            ゲーム画面の行::台詞の話者(文) => render話者の行(ui, Some(文), 内側の幅),
            ゲーム画面の行::台詞の文(_) => render最低の高さを保つ文(ui, 行, 内側の幅),
            ゲーム画面の行::台詞の送り(文) => render右下の送り(ui, 文),
            ゲーム画面の行::見出し(_)
            | ゲーム画面の行::案内(_)
            | ゲーム画面の行::進行の表示(_)
            | ゲーム画面の行::見出しの後の空き
            | ゲーム画面の行::まとまりの間の空き => render行(ui, 行),
        }
    }
}

fn calc行の高さ(ui: &egui::Ui, 文字の大きさ: f32) -> f32 {
    ui.fonts(|フォント| フォント.row_height(&egui::FontId::proportional(文字の大きさ)))
}

fn render話者の行(ui: &mut egui::Ui, 話者: Option<&String>, 内側の幅: f32) {
    let 大きさ = egui::vec2(内側の幅, calc行の高さ(ui, 台詞の話者の文字の大きさ));
    ui.allocate_ui(大きさ, |ui| {
        ui.set_min_size(大きさ);
        if let Some(文) = 話者 {
            render行(ui, &ゲーム画面の行::台詞の話者(文.clone()));
        }
    });
}

fn render最低の高さを保つ文(ui: &mut egui::Ui, 行: &ゲーム画面の行, 内側の幅: f32) {
    let 大きさ = egui::vec2(内側の幅, calc行の高さ(ui, 台詞の文の文字の大きさ) * 台詞の文の最低の行数);
    ui.allocate_ui(大きさ, |ui| {
        ui.set_min_size(大きさ);
        render行(ui, 行);
    });
}

fn render右下の送り(ui: &mut egui::Ui, 文: &str) {
    ui.add_space(台詞の送りの前の空きの量);
    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
        ui.label(egui::RichText::new(文).size(台詞の送りの文字の大きさ).color(台詞の送りの色));
    });
}
