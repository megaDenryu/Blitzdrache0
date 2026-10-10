//! パス別GPU時間の報告から空パスの平均ミリ秒を読む工程。
//! 受け取るのは終了時報告、返すのは空パスの移動平均ミリ秒である。
//! 行の形は「  空: 0.0154 ms」であり、パス名はレンダラーのパス宣言と一致する。
//!
//! パス名を見出しと鍵の両方で持つのは、この文字列が行の先頭に立つ接頭辞であると同時に、
//! 続く語を値として結ぶ鍵でもあるためである。

use crate::acceptance::{検収Error, 終了時報告};
use crate::report_heading::報告の見出し;
use crate::report_line_key::{報告の行の鍵, 鍵に値が結ばれる形};

const 表の見出し: 報告の見出し = 報告の見出し::from定数("パス別GPU時間");
const 空パスの行の接頭辞: 報告の見出し = 報告の見出し::from定数("空:");
const 空パスの鍵: 報告の行の鍵 = 報告の行の鍵::from定数("空:");

pub(super) fn try_空パスの平均ミリ秒を読む(報告: &終了時報告) -> Result<f64, 検収Error> {
    報告.try_見出しの区画(表の見出し)?.try_接頭辞の行(&空パスの行の接頭辞)?.try_鍵に結ばれた数(&空パスの鍵, 鍵に値が結ばれる形::次の語が値である)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::acceptance::検収の実行名;

    const 標本の実行名: 検収の実行名 = 検収の実行名::from定数("sky_draw_gpu_time");
    const 標本: &str = "パス別GPU時間(移動平均、60フレーム窓):\n  シーン描画: 0.0105 ms\n  空: 0.0154 ms\n  シャドウ: 0.0050 ms\n";

    fn from標準出力(標準出力: &str) -> 終了時報告 {
        終了時報告::取り込む(&標本の実行名, 標準出力.to_string(), String::new())
    }

    #[test]
    fn 空パスの行から平均msを読む() {
        assert!((try_空パスの平均ミリ秒を読む(&from標準出力(標本)).unwrap() - 0.0154).abs() < 1e-9);
    }

    #[test]
    fn 区画が無ければ失敗にする() {
        assert!(try_空パスの平均ミリ秒を読む(&from標準出力("何もない出力\n")).is_err());
    }

    #[test]
    fn 区画に空の行が無ければ失敗にする() {
        assert!(try_空パスの平均ミリ秒を読む(&from標準出力("パス別GPU時間:\n  シーン描画: 0.0105 ms\n")).is_err());
    }
}
