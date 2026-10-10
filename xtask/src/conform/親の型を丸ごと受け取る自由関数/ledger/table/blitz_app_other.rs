//! `blitz_app`のアプリのモジュールの木を除いた未是正の自由関数の一覧。検収の報告と入力の状態を丸ごと受け取るものが並ぶ。
//!
//! 注意: この一覧への追加は禁止する。減らす方向にのみ動かす。削除できるのは、その工程が自分の触るものだけを
//! 名前の付いた引数で受け取る形へ直したときか、操作を親の型のメソッドへ移したときだけである。

use super::super::{区画の一覧, 未是正の自由関数};

const 項目一覧: [未是正の自由関数; 17] = [
    未是正の自由関数::new("src/cli/types/frame_dump_setting.rs", "check走査の書き出し先", "フレームダンプ指定"),
    未是正の自由関数::new("src/input/confirm.rs", "蓄積からカメラの操作意図を確定する", "入力状態"),
    未是正の自由関数::new("src/input/ingest.rs", "applyカーソル移動", "入力状態"),
    未是正の自由関数::new("src/input/ingest.rs", "applyキー入力", "入力状態"),
    未是正の自由関数::new("src/input/ingest.rs", "applyホイール", "入力状態"),
    未是正の自由関数::new("src/input/ingest.rs", "winit事象を入力状態へ反映する", "入力状態"),
    未是正の自由関数::new("src/input/ingest.rs", "apply左ボタン", "入力状態"),
    未是正の自由関数::new("src/reports/cloth_xpbd_reference/lines.rs", "曲げの硬さを出す", "曲げの硬さの観測"),
    未是正の自由関数::new("src/reports/cloth_xpbd_reference/lines.rs", "硬さを出す", "硬さの観測"),
    未是正の自由関数::new("src/reports/indirect_probe.rs", "代表板を照合する", "照合の材料"),
    未是正の自由関数::new("src/reports/indirect_probe.rs", "try_板1枚を照合する", "照合の材料"),
    未是正の自由関数::new("src/reports/indirect_probe/expected_color.rs", "calc期待", "期待の材料"),
    未是正の自由関数::new("src/reports/indirect_probe/specular_lookup.rs", "注入した鏡面の色", "鏡面の参照先"),
    未是正の自由関数::new("src/reports/sky_pixel.rs", "代表画素を照合する", "照合の材料"),
    未是正の自由関数::new("src/reports/sky_pixel.rs", "check空の代表画素", "照合の材料"),
    未是正の自由関数::new("src/reports/sky_pixel/expected_radiance.rs", "try_calc期待", "期待の材料"),
    未是正の自由関数::new("src/reports/sky_pixel/view_ray.rs", "try_calc画素の視線", "照合の材料"),
];

pub fn 一覧() -> 区画の一覧 {
    区画の一覧::new("crates/blitz_app", &項目一覧)
}
