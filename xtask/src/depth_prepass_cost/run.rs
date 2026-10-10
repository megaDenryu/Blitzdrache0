//! 条件1つを子プロセスとして1回起動する工程。受け取るのは1回ぶんの材料、返すのはその実行の標準出力である。
//!
//! 起動するのはベンチ実行(`--benchmark-frames`)であり、スモーク実行の自己操作を入れない。計測窓へ自己操作の描画を混ぜないためである。
//! 実行ファイルを直に叩くのは`indirect-cost`と同じで、計測窓へcargoのビルド判定を混ぜないためである。
//! 標準出力をファイルへ落とすのは、誰も読まないパイプが埋まると子プロセスが書き込みで止まるためである。

use super::error::深度プリパスの費用計測Error;
use super::plan::実行の指定;
use super::schedule::{周回の位置, 実行条件};
use crate::acceptance::{世界を読ませて報告を採る実行環境, 終了時報告};
use crate::リリースビルド::計測の出力のパス;
use blitz_file::絶対ファイルパス;

pub(super) struct 実行の材料<'a> {
    pub(super) 実行環境: &'a 世界を読ませて報告を採る実行環境,
    pub(super) 出力先: &'a 計測の出力のパス,
    pub(super) シェーダー入口: &'a 絶対ファイルパス,
    pub(super) 指定: &'a 実行の指定,
    pub(super) 条件: &'a 実行条件,
    pub(super) 位置: 周回の位置,
    pub(super) 実行番号: usize,
}

impl 実行の材料<'_> {
    pub(super) fn try_一回走らせる(&self) -> Result<終了時報告, 深度プリパスの費用計測Error> {
        let 標準出力先 = self.出力先.実行のログのファイル(format!("run_{}_周回{}_{}", self.実行番号, self.位置.周回番号, self.条件.名前));
        println!("[xtask] depth-prepass-cost実行{}: 周回{}の{}番目 {}", self.実行番号, self.位置.周回番号, self.位置.順序位置, self.条件.名前);
        let 報告 = self.実行環境.try_報告を採る(self.条件.try_実行名を組む("cost")?, &self.to起動指定())?;
        let 書き出し = 標準出力先.try_一時ファイル経由で書き込む(報告.本文().as_bytes());
        書き出し.map_err(|誤り| 深度プリパスの費用計測Error::実行の標準出力を書けなかった { パス: 標準出力先, 誤り })?;
        Ok(報告)
    }

    fn to起動指定(&self) -> crate::acceptance::アプリの起動指定 {
        self.条件
            .to計測の起動指定(self.指定.フレーム数, self.指定.一日内秒.as_ref())
            .選択肢をまとめて足す(&["--report-gpu-times", "--report-gpu-frame-times"])
            .ファイルを値に持つ選択肢を足す("--shader-source", self.シェーダー入口)
    }
}
