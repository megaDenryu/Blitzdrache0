//! Issue #103の段階A(一次計測)の計器。刻みが2倍になる平行移動(坂の面の法線の向きへ20.4999メートル)と傾きの
//! 正接0.58を重ねた坂を、受理の許容差の倍率1倍と2倍の2本の軌道で600刻み進め、分類が分岐する細分3341の手前から
//! 後ろまでの窓で、同じ配置へ1倍と2倍を当てた擬似逆行列の内訳(固有の向きの採否・行ごとの乗数の増分と元の行空間の残差)・
//! 反復ごとの円錐の量・倍精度の参照の3つの由来を綴る。受理の倍率を受理の判定だけへ届かせた0.5倍の軌道も同じ窓で書き出し、
//! 0.5倍の滑走(段階Cの表29)が同じ機構かを分ける。合否は判定しない。本番の判定と閾値と既定は1つも変えていない。
//! 段階A2の計器(`candidate_axes`と`eigen_floor_band`)と段階A3の計器(`noise_floor_discard`・`eigen_floor_ratio`・
//! `eigen_relative_spread_record`・`double_precision_rank`)と段階A4の計器(`relative_origin_discard`・
//! `relative_origin_direction_detail`・`relative_origin_slope_tolerance`)と段階A5の計器(`noise_floor_by_box_arm`・`contact_identity_by_posture`・`increment_uncertainty_record`・`discarded_component_on_rows`・`alternative_discard_record`・`relative_eigenvalue_margin`)と段階A6の計器(`alternative_discard_regression`・`first_cone_crossing`・`cone_ratio_before_sliding`)も
//! 段階Bの計器(`branch_divergence_window`・`branch_direction_line`・`branch_substep_quantities`)も
//! 段階Cの計器も同じ場面と同じ窓を読むため、この木の下の`stage_c_probes`に置く(4本で14ファイルになり、
//! このファイルのモジュールの宣言が100行を超えたため1つの木へ分けた)。
//! 実行は `cargo test -p blitz_sim --release 固有の向きの採否 -- --ignored --nocapture` である。
//! 参照: `_doc/計測/剛体の接触の静止摩擦の許容差依存の診断_2026-09-09.md`

#![cfg(test)]
#![allow(clippy::unwrap_used)]

#[path = "固有の向きの切り替え/alternative_discard_record.rs"]
mod alternative_discard_record;
#[path = "固有の向きの切り替え/代わりの捨て方の退行.rs"]
mod 代わりの捨て方の退行;
#[path = "固有の向きの切り替え/branch_direction_line.rs"]
mod branch_direction_line;
#[path = "固有の向きの切り替え/branch_divergence_window.rs"]
mod branch_divergence_window;
#[path = "固有の向きの切り替え/細分一本から読んだ名前つきの量listdef.rs"]
mod 細分一本から読んだ名前つきの量listdef;
#[path = "固有の向きの切り替え/候補の軸.rs"]
mod 候補の軸;
#[path = "固有の向きの切り替え/円錐の行.rs"]
mod 円錐の行;
#[path = "固有の向きの切り替え/滑走の前の円錐の比.rs"]
mod 滑走の前の円錐の比;
#[path = "固有の向きの切り替え/円錐の比の振れdef.rs"]
mod 円錐の比の振れdef;
#[path = "固有の向きの切り替え/姿勢ごとの接触の識別.rs"]
mod 姿勢ごとの接触の識別;
#[path = "固有の向きの切り替え/行に載る捨てた成分.rs"]
mod 行に載る捨てた成分;
#[path = "固有の向きの切り替え/捨てた向きの詳細.rs"]
mod 捨てた向きの詳細;
#[path = "固有の向きの切り替え/倍精度の階数.rs"]
mod 倍精度の階数;
#[path = "固有の向きの切り替え/固有値の下限の帯.rs"]
mod 固有値の下限の帯;
#[path = "固有の向きの切り替え/固有値の下限の比.rs"]
mod 固有値の下限の比;
#[path = "固有の向きの切り替え/eigen_relative_spread_record.rs"]
mod eigen_relative_spread_record;
#[path = "固有の向きの切り替え/最初に円錐を超えた細分.rs"]
mod 最初に円錐を超えた細分;
#[path = "固有の向きの切り替え/increment_uncertainty_record.rs"]
mod increment_uncertainty_record;
#[path = "固有の向きの切り替え/箱の腕ごとの雑音の床.rs"]
mod 箱の腕ごとの雑音の床;
#[path = "固有の向きの切り替え/雑音の床の破棄.rs"]
mod 雑音の床の破棄;
#[path = "固有の向きの切り替え/雑音の床の退行.rs"]
mod 雑音の床の退行;
#[path = "固有の向きの切り替え/相対固有値の余裕.rs"]
mod 相対固有値の余裕;
#[path = "固有の向きの切り替え/基準原点に相対な向きの詳細.rs"]
mod 基準原点に相対な向きの詳細;
#[path = "固有の向きの切り替え/基準原点に相対な破棄.rs"]
mod 基準原点に相対な破棄;
#[path = "固有の向きの切り替え/基準原点に相対な坂の許容差.rs"]
mod 基準原点に相対な坂の許容差;
#[path = "固有の向きの切り替え/行ごとの表の行.rs"]
mod 行ごとの表の行;
#[path = "固有の向きの切り替え/stage_c_probes.rs"]
mod stage_c_probes;
#[path = "固有の向きの切り替え/接線の雑音の床.rs"]
mod 接線の雑音の床;
#[path = "固有の向きの切り替え/trajectory.rs"]
mod trajectory;
#[path = "固有の向きの切り替え/一本の軌道の集計def.rs"]
mod 一本の軌道の集計def;
#[path = "固有の向きの切り替え/window.rs"]
mod window;

use blitz_math::メートル;

use super::case::許容差依存の診断の場合;
use super::行の許容::刻みを二倍にする長さ;
use super::段階a1の場面からの一つの変更def::段階A1の場面からの一つの変更;
use crate::contact::normal_tangential_system::{受理の倍率の届く先, 接線の行への許容差の適用規則, 解けたと見なす許容差の倍率, 試験の許容差の適用規則};
use trajectory::一本の軌道を窓つきで綴る;
use window::細分を綴る窓;

const 敵対の傾きの正接: f32 = 0.58;
// 段階Cの`stage_c/failure_probe`が綴った、受理2倍の軌道が最初に滑走中と印された細分。窓はこの前後を覆う。
const 分類が分岐する細分: usize = 3341;
const 窓が分岐より前に覆う細分の本数: usize = 21;
const 窓が分岐より後に覆う細分の本数: usize = 4;

pub(super) fn 遠方の正接零点五八の場合() -> 許容差依存の診断の場合 {
    許容差依存の診断の場合 {
        静止摩擦係数の値: 0.6,
        傾きの正接: 敵対の傾きの正接,
        鉛直軸まわりの回しの度: 0.0,
        許容差の比: 1.0,
        行への適用規則: 接線の行への許容差の適用規則::許容差以下の接線変位の拘束行を追加しない,
        変更: 段階A1の場面からの一つの変更::坂の面の法線の向きへ動かす {
            長さ: メートル::new(刻みを二倍にする長さ)
        },
    }
}

fn 窓の始まりの細分() -> usize {
    分類が分岐する細分 - 窓が分岐より前に覆う細分の本数
}

fn 窓の終わりの細分() -> usize {
    分類が分岐する細分 + 窓が分岐より後に覆う細分の本数
}

#[test]
#[ignore = "計器であり合否を判定しない。実行は --ignored --nocapture を付ける"]
fn 固有の向きの採否_遠方の正接零点五八を受理一倍と二倍の窓で読む() {
    for 比 in [1.0, 2.0] {
        let 適用規則 = 試験の許容差の適用規則::本番と同じ適用規則().受理の倍率を差し替える(解けたと見なす許容差の倍率::from比(比));
        let 窓 = 細分を綴る窓::入口も読む {
            始まりの細分: 窓の始まりの細分(),
            終わりの細分: 窓の終わりの細分(),
        };
        一本の軌道を窓つきで綴る(&遠方の正接零点五八の場合(), 適用規則, 窓);
    }
}

#[test]
#[ignore = "計器であり合否を判定しない。実行は --ignored --nocapture を付ける"]
fn 固有の向きの採否_受理の判定だけへ届く零点五倍の退避を綴る() {
    let 適用規則 = 試験の許容差の適用規則::本番と同じ適用規則()
        .受理の倍率を差し替える(解けたと見なす許容差の倍率::from比(0.5))
        .届く先を差し替える(受理の倍率の届く先::受理の判定だけ);
    let 窓 = 細分を綴る窓::円錐と退避だけを綴る {
        始まりの細分: 窓の始まりの細分(),
        終わりの細分: 窓の終わりの細分(),
    };
    一本の軌道を窓つきで綴る(&遠方の正接零点五八の場合(), 適用規則, 窓);
}
