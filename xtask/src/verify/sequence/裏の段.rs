//! 静的解析の段を、段の列を回し始める前に裏で走らせ始め、順番が来たら溜めた出力を流す。全体の時間を、段の合計から一番長い段に近い時間まで縮めるためである。
//! 裏で走らせるのは、前提の段を持たない静的解析の段だけである。ほかの cargo の段は、ビルドのロックで静的解析が終わるのを待つだけで、正しく動く。

use super::super::コード健康診断の実行error::コード健康診断の実行Error;
use super::super::コード健康診断の指定def::失敗後の進め方;
use super::super::コード健康診断の段def::コード健康診断の段;
use super::super::工程の時間def::工程の時間;
use super::super::裏の子プロセスdef::裏の子プロセス;
use super::コード健康診断の実行係;

pub(super) struct 裏で走る段 {
    段: コード健康診断の段,
    子: 裏の子プロセス,
}

impl コード健康診断の実行係 {
    /// 全部の段を走らせる形のときだけ、列の中の裏で走らせてよい段を起動する。`--fail-fast` は先に落ちた段で止める約束のため起動しない。
    pub(super) fn try_裏で走らせる段を起動する(&self, 列: &[コード健康診断の段]) -> Result<Option<裏で走る段>, コード健康診断の実行Error> {
        if self.指定.失敗後の進め方() == 失敗後の進め方::最初の失敗で止める {
            return Ok(None);
        }
        let Some(段) = 列.iter().copied().find(|段| 段.裏で走らせてよい()) else {
            return Ok(None);
        };
        let 子 = 裏の子プロセス::起動する(段.try_命令を作る(self.指定.変えたファイルの参照())?);
        Ok(Some(裏で走る段 { 段, 子 }))
    }

    /// 番が来た段が裏で走っていれば、`Some((成否, 子が走っていた時間))` を返す。実行の行は表で走らせた段と同じに出す。
    pub(super) fn try_裏で走った段なら流す(&self, 段: コード健康診断の段, 裏: &mut Option<裏で走る段>) -> Result<Option<(bool, 工程の時間)>, コード健康診断の実行Error> {
        if !裏.as_ref().is_some_and(|走っている| 走っている.段 == 段) {
            return Ok(None);
        }
        let Some(走っている) = 裏.take() else {
            return Ok(None);
        };
        self.出力係.try_標準出力へ行を流す(&format!("[xtask] {} を実行", 段.実行の表示()))?;
        let (出力, 時間) = 走っている.子.try_終わりを待つ()?;
        Ok(Some((self.出力係.try_溜めた出力を流す(&出力)?, 時間)))
    }
}
