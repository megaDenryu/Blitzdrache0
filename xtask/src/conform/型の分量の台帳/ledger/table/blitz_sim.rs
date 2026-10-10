//! blitz_simの剛体と接触の型ごとの分量の一覧。1行が1つの型の現状を写す。
//!
//! 注意: この一覧への追加は、閾値を超える型を新しく作ってよいという意味ではない。
//! 値を増やす向きへ書き換えてよいのは、増加が設計上避けられないと判断したときだけである。
//! 並びは根からのパスと型名をこの順で比べた文字コード順である。

use super::super::{区画の一覧, 台帳の行};

const モジュールの根: &str = "crates/blitz_sim/src";

const 行一覧: [台帳の行; 13] = [
    台帳の行::構造体("contact/normal_tangential_system/reduced_system.rs", "有効な行だけを抜き出した連立方程式", 6, 8, 20),
    台帳の行::構造体("contact/normal_tangential_system/system.rs", "接触点集合の法線と接線の連立方程式", 9, 5, 37),
    台帳の行::構造体("contact/normal_tangential_system/単精度の解の内訳def.rs", "単精度の解の内訳", 1, 11, 6),
    台帳の行::構造体("contact/normal_tangential_system/許容差の適用.rs", "試験の許容差の適用規則", 4, 7, 21),
    台帳の行::構造体("contact/pipeline/剛体の接触の工程def.rs", "剛体の接触の一刻みの工程", 7, 5, 19), // 試験の工程を組む自由関数を、作る型の関連関数へ移して閾値に達した
    台帳の行::構造体("contact/pipeline/接触の解法ソルバーdef.rs", "接触の解法ソルバー", 5, 3, 10),
    台帳の行::構造体("contact/scene/numeric_contract_record/許容差依存/substep_record.rs", "許容差依存の細分の記録", 3, 14, 9),
    台帳の行::構造体("contact/scene/一つの箱と静的な直方体の場面def.rs", "一つの箱と静的な直方体の場面", 24, 18, 44),
    台帳の行::構造体("contact/scene/場面の設定def.rs", "場面の設定", 0, 12, 0),
    台帳の行::構造体("contact/symmetric_system/対称な連立方程式の固有分解def.rs", "対称な連立方程式の固有分解", 3, 3, 17),
    台帳の行::構造体("contact/剛体と剛体の接触拘束def.rs", "剛体と剛体の接触拘束", 4, 5, 26),
    台帳の行::構造体("contact/剛体と静的世界の接触拘束def.rs", "剛体と静的世界の接触拘束", 4, 5, 27),
    台帳の行::構造体("剛体の状態と作用/body.rs", "剛体", 4, 5, 19),
];

pub fn 一覧() -> 区画の一覧 {
    区画の一覧::new(モジュールの根, &行一覧, file!())
}
