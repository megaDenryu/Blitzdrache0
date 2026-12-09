//! 板の行1つを、行の種類ごとの大きさと色でeguiへ描く。会話の板の特別な並べ方(固定の幅・最低の高さ・右下の送り)は含まない。

use blitz_world_execution::ホストが使う名前::{ゲーム画面の板, ゲーム画面の行};

use super::見た目の値::{
    まとまりの間の空きの量, 台詞の送りの色, 台詞の送りの文字の大きさ, 台詞の文の文字の大きさ, 台詞の話者の文字の大きさ, 台詞の話者の色, 案内の文字の大きさ, 文字の色,
    見出しの後の空きの量, 見出しの文字の大きさ, 進行の文字の大きさ,
};

// 板の行を上から順に描く。
pub(super) fn render板の行(ui: &mut egui::Ui, 板: &ゲーム画面の板) {
    for 行 in 板.行一覧() {
        render行(ui, 行);
    }
}

// 行1つを、種類に決まった大きさと色で描く。
pub(super) fn render行(ui: &mut egui::Ui, 行: &ゲーム画面の行) {
    match 行 {
        ゲーム画面の行::見出し(文) => {
            ui.label(egui::RichText::new(文).size(見出しの文字の大きさ).color(文字の色).strong());
        }
        ゲーム画面の行::案内(文) => {
            ui.label(egui::RichText::new(文).size(案内の文字の大きさ).color(文字の色));
        }
        ゲーム画面の行::進行の表示(文) => {
            ui.label(egui::RichText::new(文).size(進行の文字の大きさ).color(文字の色).strong());
        }
        ゲーム画面の行::見出しの後の空き => ui.add_space(見出しの後の空きの量),
        ゲーム画面の行::まとまりの間の空き => ui.add_space(まとまりの間の空きの量),
        ゲーム画面の行::台詞の話者(文) => {
            ui.label(egui::RichText::new(文).size(台詞の話者の文字の大きさ).color(台詞の話者の色).strong());
        }
        ゲーム画面の行::台詞の文(文) => {
            ui.add(egui::Label::new(egui::RichText::new(文).size(台詞の文の文字の大きさ).color(文字の色)).wrap_mode(egui::TextWrapMode::Wrap));
        }
        ゲーム画面の行::台詞の送り(文) => {
            ui.label(egui::RichText::new(文).size(台詞の送りの文字の大きさ).color(台詞の送りの色));
        }
    }
}
