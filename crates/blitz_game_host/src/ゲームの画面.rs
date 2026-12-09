//! ゲームが宣言した板と行をeguiで描く。文字と配置の宣言はゲーム側、数値による描き方はここで持つ。
//! 板は呼び出し側が渡す描く範囲(egui の矩形)の中央か左上へ置き、範囲の外には描かない。画面全体へ描く側は画面全体の矩形を渡す。
//! この画面はマウスもキーも受け取らない。操作は共通入力層が確定してゲームの操作意図へ写すためである。日本語のフォントは呼ぶ側が用意する。

use blitz_world_execution::ホストが使う名前::{ゲーム画面の板, ゲーム画面の板の配置, ゲーム画面の行, ゲーム画面の表示内容};

const 見出しの文字の大きさ: f32 = 44.0;
const 案内の文字の大きさ: f32 = 20.0;
const 進行の文字の大きさ: f32 = 22.0;
const 文字の色: egui::Color32 = egui::Color32::from_rgb(245, 245, 240); // 地面も空も明るさが時刻で動くため、どちらの上でも読める白で固定し、後ろへ暗い板を敷いて差を作る。
const 敷く板の色: egui::Color32 = egui::Color32::from_black_alpha(170); // 地面の緑と空の水色のどちらの上でも文字が浮くだけの濃さを取る。
const 板の内側の余白: f32 = 28.0;

/// 宣言された板を、`範囲`の中へ描く。範囲の外には描かない。
pub fn renderゲームの画面(ctx: &egui::Context, 範囲: egui::Rect, 表示内容: &ゲーム画面の表示内容) {
    for 板 in 表示内容.板一覧() {
        let (基準, ずらし量) = match 板.配置() {
            ゲーム画面の板の配置::中央 => (egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)),
            ゲーム画面の板の配置::左上 => (egui::Align2::LEFT_TOP, egui::vec2(24.0, 24.0)),
            ゲーム画面の板の配置::下 => (egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0)),
        };
        // 置き位置の基準と範囲の外の切り取りは、egui が `constrain_to` の範囲で決める。範囲が画面全体なら、constrain_to を呼ばない既定と同じ絵になる。
        egui::Area::new(egui::Id::new(板.名前().as文字列())).constrain_to(範囲).anchor(基準, ずらし量).show(ctx, |ui| {
            // 地面の明るさは時刻と自動露出で動くため、板を敷かないと読める時刻と読めない時刻ができる。
            egui::Frame::NONE.fill(敷く板の色).inner_margin(板の内側の余白).corner_radius(8.0).show(ui, |ui| match 板.配置() {
                ゲーム画面の板の配置::中央 => {
                    ui.vertical_centered(|ui| render板の行(ui, 板));
                }
                ゲーム画面の板の配置::左上 => render板の行(ui, 板),
                ゲーム画面の板の配置::下 => render板の行(ui, 板),
            });
        });
    }
}

fn render板の行(ui: &mut egui::Ui, 板: &ゲーム画面の板) {
    for 行 in 板.行一覧() {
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
            ゲーム画面の行::見出しの後の空き => ui.add_space(16.0),
            ゲーム画面の行::まとまりの間の空き => ui.add_space(12.0),
            ゲーム画面の行::台詞の話者(文) => {
                ui.label(egui::RichText::new(文).size(案内の文字の大きさ).color(文字の色));
            }
            ゲーム画面の行::台詞の文(文) => {
                ui.label(egui::RichText::new(文).size(案内の文字の大きさ).color(文字の色));
            }
            ゲーム画面の行::台詞の送り(文) => {
                ui.label(egui::RichText::new(文).size(案内の文字の大きさ).color(文字の色));
            }
        }
    }
}
