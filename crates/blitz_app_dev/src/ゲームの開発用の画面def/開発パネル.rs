//! @explain @purpose 開発パネル(判断34): パス別GPU時間・フレーム時間・検証層の指摘件数と露出スライダー(判断39)を1枚の小ウインドウにまとめる。
//! 英語表記(egui既定フォントはCJKグリフを持たないため)。

use std::ops::RangeInclusive;

use blitz_app::開発用の画面の材料;
use blitz_appearance::露出倍率;
use blitz_running_world::アニメーションのブレンド係数;

use super::編集中の表示設定def::編集中の表示設定;

// @contract @purpose 露出のスライダーが動かせる下限と上限。上下2段階の明暗を確認できる幅であり、どちらも露出倍率の受理範囲の内側にある。
// UIの語彙であるため露出倍率の型(`blitz_appearance`)に置かず、スライダーを置くここが持つ。
const 露出のスライダーの範囲: RangeInclusive<f32> = 0.25..=4.0;

pub(super) fn render開発パネル(ctx: &egui::Context, 材料: &開発用の画面の材料, フレーム時間ミリ秒: f64, 編集中の表示設定: &mut 編集中の表示設定) {
    egui::Window::new("Blitzdrache0 dev").resizable(false).show(ctx, |ui| {
        // @external @explain フレーム間隔はFIFO提示のvsync待ちを含むため、60Hz環境では約16.7msが基準になるが、OSの画面合成や提示期限の超過で更新間隔が2倍になり得る。
        // GPUの実際の処理量はパス別GPU時間の合計で読む(判断50・67: 両者を分離して診断する)。
        ui.label(format!("frame interval: {フレーム時間ミリ秒:.3} ms (vsync待ち込み。60Hzなら約16.7msが正常)"));
        let gpu合計: f64 = 材料.パス別gpu時間list().iter().map(|&(_, 分布)| 分布.平均ミリ秒()).sum();
        ui.label(format!("GPU合計: {gpu合計:.4} ms"));
        ui.label(format!("validation issues: {}", 材料.検証層の指摘件数()));
        ui.separator();
        露出のスライダーを置く(ui, 編集中の表示設定.露出mut());
        // @explain アニメーションクリップ2本のブレンド係数(判断45)。スキン無しシーンでは効果を持たない。
        let ブレンドの範囲 = アニメーションのブレンド係数::スライダーの範囲();
        ui.add(egui::Slider::new(編集中の表示設定.ブレンドmut().スライダーへ貸す(), ブレンドの範囲).text("blend"));
        ui.separator();
        ui.label("GPU time per pass (moving average):");
        if 材料.パス別gpu時間list().is_empty() {
            ui.label("  (not available on this device)");
        } else {
            for &(名前, 分布) in 材料.パス別gpu時間list() {
                ui.label(format!("  {名前}: {:.4} ms", 分布.平均ミリ秒()));
            }
        }
    });
}

// @purpose @explain 露出は倍率のため対数スケールで動かす。eguiが`&mut f32`しか受けないため生値を取り出して渡し、動かされたときだけ包み直す。
fn 露出のスライダーを置く(ui: &mut egui::Ui, 露出: &mut 露出倍率) {
    let mut 生値 = 露出.値();
    if ui.add(egui::Slider::new(&mut 生値, 露出のスライダーの範囲).logarithmic(true).text("exposure")).changed() {
        *露出 = 露出倍率::try_new(生値).unwrap_or_else(|エラー| panic!("露出のスライダーが露出倍率の受理範囲の外の値を返した(スライダーの範囲は受理範囲の内側にあるはずである): {エラー}"));
    }
}
