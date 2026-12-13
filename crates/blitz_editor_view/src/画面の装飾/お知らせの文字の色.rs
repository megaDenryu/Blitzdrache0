//! 失敗と案内と完了のお知らせの文字の色を決める。案内と完了は本文と同じ色である。パネルの中で失敗を知らせる文字も同じ色を使う。

use blitz_art_nouveau_ornament::飾りの形::飾りの見た目::画面の色;
use sengen_egui::色;

use super::テーマの定数::to_sengen_eguiの色;
use crate::{お知らせKind, 画面のデザイン};

/// 文字色の上書き。完了にはその場の本文の色を使う。
pub(crate) const fn お知らせの文字の色(デザイン: 画面のデザイン, 種類: お知らせKind) -> Option<色> {
    match 種類 {
        お知らせKind::失敗 => Some(match デザイン {
            画面のデザイン::標準 => 色::from_rgb(240, 120, 110),
            画面のデザイン::ミュシャ風 => to_sengen_eguiの色(画面の色::朱色),
        }),
        お知らせKind::案内 | お知らせKind::完了 => None,
    }
}
