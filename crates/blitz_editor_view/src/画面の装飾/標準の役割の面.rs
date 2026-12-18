//! @explain @coupled 標準の役割の面: 標準のデザインで、役割と部品の状態から、地の色と輪郭の線を決める。色は材料の egui の見た目(テーマ)から取り、色の値を持たない。ただし危険の輪郭は、お知らせの失敗の文字と同じ失敗の色を使う。
//! 主は強調色(選択時の背景色)で塗り、線を引かない。普通はテーマの部品の面で塗り、テーマの線の色で細い線を引く。控えめは触っていないとき地も線も描かず、乗っているときと押しているときだけ地を描く。危険は普通と同じ地に、失敗の色で普通より太い線を引く(色だけでなく太さでも見分ける)。
//! 入力中は、濃い太線を引いて焦点を見せる。ただし危険は入力中も失敗の色を残し、普通より太い線で見分ける。使えないときは、押せないと分かることを先にして、役割の差は薄めて残す(主は強調色を薄めた地、普通は淡い地に薄い線、危険は淡い地に失敗の色を薄めた普通より太い線、控えめは地も線も描かず斜線だけ)。

use egui::{Color32, Stroke};
use sengen_egui::部品の状態;

use super::お知らせの文字の色::失敗の色;
use super::ボタンの役割def::ボタンの役割;
use crate::画面のデザイン;

const 輪郭の太さ: f32 = 1.0;
const 危険の輪郭の太さ: f32 = 2.0; // 普通の輪郭の太さの2倍。失敗の色に頼らず太さでも見分ける
const 入力中の輪郭の太さ: f32 = 2.0;
const 危険の入力中の輪郭の太さ: f32 = 3.0; // 入力中の普通より太くし、失敗の色を残したまま普通と見分ける
const 押せないときの線の濃さ: f32 = 0.6;
const 押せないときの主の塗りの濃さ: f32 = 0.5;
const 乗っているときの主の塗りを明るくする割合: f32 = 0.12;
const 押しているときの主の塗りを暗くする割合: f32 = 0.15;

/// @explain 役割と状態から決まる地の色。描かないときは `None` を返す。
pub(super) fn calc地の色(役割: ボタンの役割, 状態: 部品の状態, 見た目: &egui::Visuals) -> Option<Color32> {
    if 状態.使えないか() {
        return calc押せないときの地の色(役割, 見た目);
    }
    match 役割 {
        ボタンの役割::主 => Some(calc主の地の色(状態, 見た目)),
        ボタンの役割::普通 | ボタンの役割::危険 => Some(calc部品の面の地の色(状態, 見た目)),
        ボタンの役割::控えめ if 状態.押しているか() || 状態.乗っているか() => Some(calc部品の面の地の色(状態, 見た目)),
        ボタンの役割::控えめ => None,
    }
}

/// @explain 役割と状態から決まる輪郭の線。引かないときは `None` を返す。
pub(super) fn calc輪郭の線(役割: ボタンの役割, 状態: 部品の状態, 見た目: &egui::Visuals) -> Option<Stroke> {
    if 状態.使えないか() {
        return calc押せないときの線(役割, 見た目);
    }
    if 状態.入力中か() {
        return Some(calc入力中の線(役割, 見た目));
    }
    match 役割 {
        ボタンの役割::主 | ボタンの役割::控えめ => None,
        ボタンの役割::普通 => Some(Stroke::new(輪郭の太さ, calc普通の線の色(状態, 見た目))),
        ボタンの役割::危険 => Some(Stroke::new(危険の輪郭の太さ, 失敗の色(画面のデザイン::標準))),
    }
}

/// @explain 押せないときに斜線へ使う色。
pub(super) fn calc斜線の色(見た目: &egui::Visuals) -> Color32 {
    見た目.widgets.noninteractive.fg_stroke.color.gamma_multiply(押せないときの線の濃さ)
}

// @explain @purpose 控えめは、使えるふだんに地を描かないので、使えないときも描かず、斜線と薄めた文字だけで押せないと見せる。
fn calc押せないときの地の色(役割: ボタンの役割, 見た目: &egui::Visuals) -> Option<Color32> {
    match 役割 {
        ボタンの役割::主 => Some(見た目.selection.bg_fill.gamma_multiply(押せないときの主の塗りの濃さ)),
        ボタンの役割::普通 | ボタンの役割::危険 => Some(見た目.widgets.noninteractive.weak_bg_fill),
        ボタンの役割::控えめ => None,
    }
}

// @explain @purpose 危険は、使えないときも線の太さを落とさず、普通と太さで見分ける。
fn calc押せないときの線(役割: ボタンの役割, 見た目: &egui::Visuals) -> Option<Stroke> {
    match 役割 {
        ボタンの役割::主 | ボタンの役割::控えめ => None,
        ボタンの役割::普通 => Some(Stroke::new(輪郭の太さ, calc斜線の色(見た目))),
        ボタンの役割::危険 => Some(Stroke::new(危険の輪郭の太さ, 失敗の色(画面のデザイン::標準).gamma_multiply(押せないときの線の濃さ))),
    }
}

fn calc入力中の線(役割: ボタンの役割, 見た目: &egui::Visuals) -> Stroke {
    match 役割 {
        ボタンの役割::危険 => Stroke::new(危険の入力中の輪郭の太さ, 失敗の色(画面のデザイン::標準)),
        ボタンの役割::主 | ボタンの役割::普通 | ボタンの役割::控えめ => Stroke::new(入力中の輪郭の太さ, 見た目.strong_text_color()),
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
