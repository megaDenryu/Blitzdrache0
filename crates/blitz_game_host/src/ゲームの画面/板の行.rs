//! @explain 板の行1つを、行の種類ごとの大きさと色でeguiへ描く。会話の板の特別な並べ方(固定の幅・最低の高さ・右下の送り)は含まない。

use blitz_world_execution::ホストが使う名前::{ゲーム画面の板, ゲーム画面の行};

use super::見た目の値::{
    まとまりの間の空きの量, 台詞の文の文字の大きさ, 台詞の話者の文字の大きさ, 台詞の話者の色, 台詞の送りの文字の大きさ, 台詞の送りの色, 文字の色, 案内の文字の大きさ, 見出しの後の空きの量, 見出しの文字の大きさ, 進行の文字の大きさ,
};

// @explain 板の行を上から順に描く。
pub(super) fn render板の行(ui: &mut egui::Ui, 板: &ゲーム画面の板) {
    for 行 in 板.行一覧() {
        render行(ui, 行);
    }
}

// @explain 行1つを、種類に決まった大きさと色で描く。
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
        ゲーム画面の行::台詞の話者(文) => render台詞の話者(ui, 文),
        ゲーム画面の行::台詞の文(文) => {
            ui.add(egui::Label::new(egui::RichText::new(文).size(台詞の文の文字の大きさ).color(文字の色)).wrap_mode(egui::TextWrapMode::Wrap));
        }
        ゲーム画面の行::台詞の送り(文) => render台詞の送り(ui, 文),
    }
}

// @explain @contract 台詞の話者の描き方は1か所に置く。会話の板は、話者の行の高さを空けるために行の値を作らず、この関数を直接呼ぶ。
pub(super) fn render台詞の話者(ui: &mut egui::Ui, 話者: &str) {
    ui.label(egui::RichText::new(話者).size(台詞の話者の文字の大きさ).color(台詞の話者の色).strong());
}

// @explain @contract 台詞の送りの描き方は1か所に置く。会話の板は、右下へ寄せる配置だけを自分で持ち、文字の見た目はこの関数に任せる。
pub(super) fn render台詞の送り(ui: &mut egui::Ui, 文: &str) {
    ui.label(egui::RichText::new(文).size(台詞の送りの文字の大きさ).color(台詞の送りの色));
}
