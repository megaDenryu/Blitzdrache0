//! 部品の文字の色: 描き手が受けた材料の egui の見た目(`部品を描く材料::見た目`)から、egui がその部品の文字を描くときに使う色を読む工程。入力は材料、出力は装飾のクレートの色である。
//! 明るさの比は、egui が実際に文字を描く色で測るため、egui 0.32 の部品が文字の色を選ぶ規則に合わせる。
//! - 見た目が文字の色を上書きしている(`override_text_color`)ときは、どの部品もその色で描く
//! - 文字入力(egui の TextEdit)は、状態によらず `widgets.inactive` の文字の色で描く。SengenEgui が入力中や押しているへ見た目を固定したときは、`widgets.inactive` がその状態の見た目へ入れ替わっているため、同じ所を読めば固定した見た目の色になる
//! - ボタンは、選ばれているときは選択の線の色(`selection.stroke`)、ほかは状態の見た目の文字の色で描く(`Style::interact_selectable`)
//! - 選択欄は、一覧が開いている(選ばれている)ときは `widgets.open`、ほかは状態の見た目の文字の色で描く
//! - チェックボックスは、入っていても状態の見た目の文字の色で描く(`Style::interact`)
//! 状態の見た目は、押しているか入力中なら `active`、乗っているなら `hovered`、ほかは `inactive` である(`Widgets::style`)。
//! 注意: 数値入力も種類は入力欄だが、入力中でないときは egui がボタンとして描き、乗っている・押しているときは状態の見た目の色になる。材料からは文字入力と見分けられないため、文字入力の規則で読む。
//! 注意: 使えない部品は、egui が文字と塗りを不透明度(`disabled_alpha`)で薄めて描く。ここでは薄める前の色を返し、注記にそう書く。

use blitz_art_nouveau_ornament::色::色;
use sengen_egui::{部品の状態, 部品の種類, 部品を描く材料};

/// egui がこの材料の部品の文字を描く色。薄める前の色である。
pub(super) fn calc文字の色(材料: &部品を描く材料<'_>) -> 色 {
    let 見た目 = 材料.見た目();
    let 文字の色 = 見た目.override_text_color.unwrap_or_else(|| calc種類と状態で決まる文字の色(見た目, 材料.種類(), 材料.状態()));
    let [赤, 緑, 青, 不透明度] = 文字の色.to_srgba_unmultiplied();
    色::from赤緑青(赤, 緑, 青).with不透明度(f64::from(不透明度) / 255.0)
}

fn calc種類と状態で決まる文字の色(見た目: &egui::Visuals, 種類: 部品の種類<'_>, 状態: 部品の状態) -> egui::Color32 {
    match 種類 {
        部品の種類::入力欄 => 見た目.widgets.inactive.text_color(),
        部品の種類::ボタン if 状態.選ばれているか() => 見た目.selection.stroke.color,
        部品の種類::選択欄 if 状態.選ばれているか() => 見た目.widgets.open.text_color(),
        部品の種類::ボタン
        | 部品の種類::選択欄
        | 部品の種類::チェックの箱
        | 部品の種類::アイコンのボタン
        | 部品の種類::折り畳み見出し
        | 部品の種類::ダイアログ
        | 部品の種類::連結したボタン(_)
        | 部品の種類::切り替えの群(_) => 状態の見た目(見た目, 状態).text_color(),
    }
}

fn 状態の見た目(見た目: &egui::Visuals, 状態: 部品の状態) -> &egui::style::WidgetVisuals {
    if 状態.押しているか() || 状態.入力中か() {
        &見た目.widgets.active
    } else if 状態.乗っているか() {
        &見た目.widgets.hovered
    } else {
        &見た目.widgets.inactive
    }
}
