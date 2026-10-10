//! 開発用UIの表示内容(判断34): パス別GPU時間・フレーム時間・検証層の指摘件数と
//! 露出スライダー(判断39)を1枚の小ウィンドウにまとめる。
//! 英語表記(egui既定フォントはCJKグリフを持たないため)。

use std::ops::RangeInclusive;

use blitz_appearance::露出倍率;

use super::stats::開発UI統計;
use super::表示設定;
use crate::cli::アニメーションのブレンド係数;

// 露出のスライダーが動かせる下限と上限。上下2段の明暗を確認できる幅であり、どちらも露出倍率の受理範囲の内側にある。
// UIの語彙であるため露出倍率の型(`blitz_appearance`)に置かず、スライダーを置くここが持つ。
const 露出のスライダーの範囲: RangeInclusive<f32> = 0.25..=4.0;

pub(super) fn 内容を描く(ctx: &egui::Context, 統計: &開発UI統計, 設定: &mut 表示設定) {
    egui::Window::new("Blitzdrache0 dev").resizable(false).show(ctx, |ui| {
        // フレーム間隔はFIFO提示のvsync待ちを含むため、60Hz環境では約16.7msが基準になるが、OS合成や提示期限超過で倍周期になり得る。
        // GPUの実仕事量はパス別GPU時間の合計で読む(判断50・67: 両者を分離して診断する)。
        ui.label(format!("frame interval: {:.3} ms (vsync待ち込み。60Hzなら約16.7msが正常)", 統計.フレーム時間ms));
        let gpu合計: f64 = 統計.パス別gpu時間.iter().map(|&(_, 分布)| 分布.平均ミリ秒()).sum();
        ui.label(format!("GPU合計: {gpu合計:.4} ms"));
        ui.label(format!("validation issues: {}", 統計.検証件数));
        ui.separator();
        露出のスライダーを置く(ui, 設定.露出を借りる());
        // アニメーションクリップ2本のブレンド係数(判断45)。スキン無しシーンでは効果を持たない。
        let ブレンドの範囲 = アニメーションのブレンド係数::スライダーの範囲();
        ui.add(egui::Slider::new(設定.ブレンドを借りる().スライダーへ貸す(), ブレンドの範囲).text("blend"));
        ui.separator();
        ui.label("GPU time per pass (moving average):");
        if 統計.パス別gpu時間.is_empty() {
            ui.label("  (not available on this device)");
        } else {
            for &(名前, 分布) in &統計.パス別gpu時間 {
                ui.label(format!("  {名前}: {:.4} ms", 分布.平均ミリ秒()));
            }
        }
    });
}

// 露出は倍率のため対数スケールで動かす。eguiが`&mut f32`しか受けないため生値を取り出して渡し、動かされたときだけ包み直す。
fn 露出のスライダーを置く(ui: &mut egui::Ui, 露出: &mut 露出倍率) {
    let mut 生値 = 露出.値();
    if ui.add(egui::Slider::new(&mut 生値, 露出のスライダーの範囲).logarithmic(true).text("exposure")).changed() {
        *露出 = 露出倍率::try_new(生値).unwrap_or_else(|誤り| panic!("露出のスライダーが露出倍率の受理範囲の外の値を返した(スライダーの範囲は受理範囲の内側にあるはずである): {誤り}"));
    }
}

#[cfg(test)]
mod tests {
    use blitz_appearance::露出倍率;

    use super::露出のスライダーの範囲;

    // 範囲が露出倍率の受理範囲からはみ出すと、利用者がつまみを端まで動かしただけで包み直しが失敗する。
    #[test]
    fn 露出のスライダーの両端は受理範囲の内側にある() {
        assert!(露出倍率::try_new(*露出のスライダーの範囲.start()).is_ok());
        assert!(露出倍率::try_new(*露出のスライダーの範囲.end()).is_ok());
    }
}
