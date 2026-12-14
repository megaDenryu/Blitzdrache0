//! 標準の役割の面: 標準のデザインで、役割と部品の状態から、地の色と輪郭の線を決める。色は材料の egui の見た目(テーマ)から取り、色の値を持たない。ただし危険の輪郭は、お知らせの失敗の文字と同じ失敗の色を使う。
//! 主は強調色(選択時の背景色)で塗り、線を引かない。普通はテーマの部品の面で塗り、テーマの線の色で細い線を引く。控えめは触っていないとき地も線も描かず、乗っているときと押しているときだけ地を描く。危険は普通と同じ地に、失敗の色で普通より太い線を引く(色だけでなく太さでも見分ける)。
//! 入力中は、どの役割も濃い太線を引いて焦点を見せる。使えないときは、どの役割も淡い地に薄い線を引き、押せないと分かることを先にして、役割の差は薄めて残す(主は強調色を薄めた地、危険は失敗の色を薄めた線、控えめは線を引かない)。

use egui::{Color32, Stroke};
use sengen_egui::部品の状態;

use super::お知らせの文字の色::失敗の色;
use super::ボタンの役割def::ボタンの役割;
use crate::画面のデザイン;

const 輪郭の太さ: f32 = 1.0;
const 危険の輪郭の太さ: f32 = 2.0; // 普通の輪郭の太さの2倍。失敗の色に頼らず太さでも見分ける
const 入力中の輪郭の太さ: f32 = 2.0;
const 押せないときの線の濃さ: f32 = 0.6;
const 押せないときの主の塗りの濃さ: f32 = 0.5;
const 乗っているときの主の塗りを明るくする割合: f32 = 0.12;
const 押しているときの主の塗りを暗くする割合: f32 = 0.15;

/// 役割と状態から決まる地の色。描かないときは `None` を返す。
pub(super) fn calc地の色(役割: ボタンの役割, 状態: 部品の状態, 見た目: &egui::Visuals) -> Option<Color32> {
    if 状態.使えないか() {
        return Some(calc押せないときの地の色(役割, 見た目));
    }
    match 役割 {
        ボタンの役割::主 => Some(calc主の地の色(状態, 見た目)),
        ボタンの役割::普通 | ボタンの役割::危険 => Some(calc部品の面の地の色(状態, 見た目)),
        ボタンの役割::控えめ if 状態.押しているか() || 状態.乗っているか() => Some(calc部品の面の地の色(状態, 見た目)),
        ボタンの役割::控えめ => None,
    }
}

/// 役割と状態から決まる輪郭の線。引かないときは `None` を返す。
pub(super) fn calc輪郭の線(役割: ボタンの役割, 状態: 部品の状態, 見た目: &egui::Visuals) -> Option<Stroke> {
    if 状態.使えないか() {
        return calc押せないときの線の色(役割, 見た目).map(|色| Stroke::new(輪郭の太さ, 色));
    }
    if 状態.入力中か() {
        return Some(Stroke::new(入力中の輪郭の太さ, 見た目.strong_text_color()));
    }
    match 役割 {
        ボタンの役割::主 | ボタンの役割::控えめ => None,
        ボタンの役割::普通 => Some(Stroke::new(輪郭の太さ, calc普通の線の色(状態, 見た目))),
        ボタンの役割::危険 => Some(Stroke::new(危険の輪郭の太さ, 失敗の色(画面のデザイン::標準))),
    }
}

/// 押せないときに斜線へ使う色。
pub(super) fn calc斜線の色(見た目: &egui::Visuals) -> Color32 {
    見た目.widgets.noninteractive.fg_stroke.color.gamma_multiply(押せないときの線の濃さ)
}

fn calc押せないときの地の色(役割: ボタンの役割, 見た目: &egui::Visuals) -> Color32 {
    match 役割 {
        ボタンの役割::主 => 見た目.selection.bg_fill.gamma_multiply(押せないときの主の塗りの濃さ),
        ボタンの役割::普通 | ボタンの役割::控えめ | ボタンの役割::危険 => 見た目.widgets.noninteractive.weak_bg_fill,
    }
}

fn calc押せないときの線の色(役割: ボタンの役割, 見た目: &egui::Visuals) -> Option<Color32> {
    match 役割 {
        ボタンの役割::主 | ボタンの役割::控えめ => None,
        ボタンの役割::普通 => Some(calc斜線の色(見た目)),
        ボタンの役割::危険 => Some(失敗の色(画面のデザイン::標準).gamma_multiply(押せないときの線の濃さ)),
    }
}

fn calc主の地の色(状態: 部品の状態, 見た目: &egui::Visuals) -> Color32 {
    let 強調色 = 見た目.selection.bg_fill;
    if 状態.押しているか() {
        強調色.lerp_to_gamma(Color32::BLACK, 押しているときの主の塗りを暗くする割合)
    } else if 状態.乗っているか() {
        強調色.lerp_to_gamma(Color32::WHITE, 乗っているときの主の塗りを明るくする割合)
    } else {
        強調色
    }
}

fn calc部品の面の地の色(状態: 部品の状態, 見た目: &egui::Visuals) -> Color32 {
    if 状態.押しているか() {
        見た目.widgets.active.weak_bg_fill
    } else if 状態.乗っているか() {
        見た目.widgets.hovered.weak_bg_fill
    } else {
        見た目.widgets.inactive.weak_bg_fill
    }
}

fn calc普通の線の色(状態: 部品の状態, 見た目: &egui::Visuals) -> Color32 {
    if 状態.押しているか() || 状態.乗っているか() {
        見た目.widgets.hovered.bg_stroke.color
    } else {
        見た目.widgets.noninteractive.bg_stroke.color
    }
}
