//! @explain @purpose @contract ゲームが宣言した板と行をeguiで描く。文字と配置の宣言はゲーム側、数値による描き方はここで持つ。
//! 板は呼び出し側が渡す描く範囲(egui の矩形)の中央・左上・下の中央へ置き、範囲の外には描かない。画面全体へ描く側は画面全体の矩形を渡す。
//! 「台詞の文」の行を含む板(会話の板)は、範囲の幅から決まる固定の幅で描く。見た目の数は `見た目の値` に1か所で置く。
//! この画面はマウスもキーも受け取らない。操作は共通入力層が確定してゲームの操作意図へ写すためである。日本語のフォントは呼ぶ側が用意する。

use blitz_world_execution::ホストが使う名前::{ゲーム画面の板, ゲーム画面の板の配置, ゲーム画面の表示内容};

#[path = "ゲームの画面/会話の板.rs"]
mod 会話の板;
#[path = "ゲームの画面/板の行.rs"]
mod 板の行;
#[path = "ゲームの画面/見た目の値.rs"]
mod 見た目の値;

use 会話の板::{calc会話の板の内側の幅, render会話の板, 会話の板か};
use 板の行::render板の行;
use 見た目の値::{描画範囲の端からの距離, 板の内側の余白, 板の背景の色, 板の角の丸み};

/// @explain 宣言された板を、`範囲`の中へ描く。範囲の外には描かない。
pub fn renderゲームの画面(ctx: &egui::Context, 範囲: egui::Rect, 表示内容: &ゲーム画面の表示内容) {
    for 板 in 表示内容.板一覧() {
        let (基準, ずらし量) = match 板.配置() {
            ゲーム画面の板の配置::中央 => (egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)),
            ゲーム画面の板の配置::左上 => (egui::Align2::LEFT_TOP, egui::vec2(描画範囲の端からの距離, 描画範囲の端からの距離)),
            ゲーム画面の板の配置::下 => (egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -描画範囲の端からの距離)),
        };
        // @external @explain @purpose 置き位置の基準と範囲の外の切り取りは、egui が `constrain_to` の範囲で決める。範囲が画面全体なら、constrain_to を呼ばない既定と同じ絵になる。
        // 板は入力を受けない。エディターのゲームビューの上で、板の下のドラッグとクリックがゲームビューへ届くようにするためである。
        egui::Area::new(egui::Id::new(板.名前().as文字列())).constrain_to(範囲).anchor(基準, ずらし量).interactable(false).show(ctx, |ui| {
            // @external @purpose egui は選べる文字の行を、押す・ドラッグするを感じ取る部品として当たり判定へ載せ、`interactable(false)` の範囲の中でも載せる。載ると、板の文字の上のポインタは板の下の欄を指さなくなり、エディターのゲームビューが文字の上のクリックを受け取れない。行を選べない文字にして、板が入力を受けないようにする。
            ui.style_mut().interaction.selectable_labels = false;
            // @purpose 地面の明るさは時刻と自動露出で動くため、板の背景を置かないと読める時刻と読めない時刻ができる。
            egui::Frame::NONE.fill(板の背景の色).inner_margin(板の内側の余白).corner_radius(板の角の丸み).show(ui, |ui| render板の中身(ui, 範囲, 板));
        });
    }
}

fn render板の中身(ui: &mut egui::Ui, 範囲: egui::Rect, 板: &ゲーム画面の板) {
    if 会話の板か(板) {
        render会話の板(ui, 板, calc会話の板の内側の幅(範囲));
        return;
    }
    match 板.配置() {
        ゲーム画面の板の配置::中央 => {
            ui.vertical_centered(|ui| render板の行(ui, 板));
        }
        ゲーム画面の板の配置::左上 | ゲーム画面の板の配置::下 => render板の行(ui, 板),
    }
}
