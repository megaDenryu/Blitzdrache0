//! @contract @rejected @see 空のベイク済み画像のパス別GPU時間の報告から区間が欠けているとき、落ちずに型付きエラーで失敗にすることを守る。欠けた区間を0として読むと、計器が立っていない実行が予算内として通る。
//! 参照: `xtask/src/空のベイク済み画像/gpu時間.rs` の冒頭の説明

use crate::acceptance::{検収の実行名, 終了時報告};
use crate::空のベイク済み画像::gpu時間::try_区間を読む;

const 標本の実行名: 検収の実行名 = 検収の実行名::from定数("sky_lut_gpu_time");

#[test]
fn パス別のgpu時間の報告から区間が欠けているときは落ちずに型付きエラーで失敗にする() {
    let 報告 = 終了時報告::取り込む(&標本の実行名, "パス別GPU時間:\n  空: 0.0154 ms\n".to_string(), String::new());
    assert!(try_区間を読む(&報告).is_err());
}
