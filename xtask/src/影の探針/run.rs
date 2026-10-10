//! 条件1つを子プロセスとして1回起動し、その標準出力から距離区分別の分布と計数を取り出す工程。
//! 受け取るのは1回ぶんの材料、返すのはその実行の標本である。
//! 標準出力をファイルへ落とすのは、`ow4-bench`と同じく誰も読まないパイプが埋まると子プロセスが書き込みで止まるためである。
//! 時間再構成は`--no-taa`で外す。段3b以前に採った値と並べて読むため、パスを1本足した条件へ計測窓を変えない。

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use crate::acceptance::{アプリの起こし方, 検収の実行名, 終了時報告};
use crate::リリースビルド::計測の出力のパス;

use super::error::律速切り分けの計測Error;
use super::parse;
use super::plan::{実行の指定, 条件の時刻, 計測条件};
use super::record::一標本;

const 起動時シーン: &str = "terrain_origin";
const 先読み半径: &str = "2";
/// 静止先読み120、往復80、整定120の合計。`ow4-bench`と同じ経路と長さにするのは、両者の値を並べて読めるようにするためである。
const フレーム数: &str = "320";
const 上限バイト数: u64 = 512 * 1024 * 1024;

pub(super) struct 実行の材料<'a> {
    pub(super) 出力先: &'a 計測の出力のパス,
    pub(super) アセットルート: &'a 絶対ディレクトリパス,
    pub(super) シェーダー入口: &'a 絶対ファイルパス,
    pub(super) 指定: &'a 実行の指定,
    pub(super) 条件: &'a 計測条件,
    pub(super) 実行番号: usize,
}

impl 実行の材料<'_> {
    pub(super) fn try_一回走らせる(&self) -> Result<一標本, 律速切り分けの計測Error> {
        let 標準出力先 = self.出力先.実行のログのファイル(実行名の文字列を組む(self.実行番号));
        let 引数一覧 = self.to起動の引数();
        println!("[xtask] shadow-probe実行{}: {}", self.実行番号, self.条件.名前);
        let 起こし方 = アプリの起こし方::構築済みのリリース版を直に起動する;
        let 出力 = 起こし方.intoコマンド().args(&引数一覧).output().map_err(|誤り| 律速切り分けの計測Error::アプリを起こせなかった {
            起こし方: 起こし方.表示用の表記(), 誤り
        })?;
        let 標準出力 = String::from_utf8_lossy(&出力.stdout).into_owned();
        標準出力先
            .try_一時ファイル経由で書き込む(標準出力.as_bytes())
            .map_err(|誤り| 律速切り分けの計測Error::実行の標準出力を書けなかった { パス: 標準出力先.clone(), 誤り })?;
        if !出力.status.success() {
            return Err(律速切り分けの計測Error::実行が失敗して終わった {
                実行番号: self.実行番号,
                終了状態: 出力.status.to_string(),
            });
        }
        let 報告 = 終了時報告::取り込む(&検収の実行名::try_new(&実行名の文字列を組む(self.実行番号))?, 標準出力, String::from_utf8_lossy(&出力.stderr).into_owned());
        Ok(parse::try_標本を取り出す(&報告, self.実行番号, self.条件.名前)?)
    }
}

/// 報告の読み取りが破れたときの文面が名指す実行名。標準出力を落としたログのファイル名と同じ文字列にして、
/// 破れた実行の証拠を読み手がそのまま開けるようにする。
fn 実行名の文字列を組む(実行番号: usize) -> String {
    format!("run_{実行番号:03}")
}

impl 実行の材料<'_> {
    /// その実行が使う一日内時刻。太陽高度の軸の条件だけが自分の秒を持ち、他の軸は実行の指定へ従う。
    /// 同じ`--time-of-day`を2回渡して後勝ちに頼らないのは、渡す語の並びを変えただけで条件が変わる形にしないためである。
    fn 一日内時刻の秒(&self) -> u32 {
        match self.条件.時刻 {
            条件の時刻::実行の指定に従う => self.指定.一日内時刻の秒,
            条件の時刻::秒で固定(秒) => 秒,
        }
    }

    fn to起動の引数(&self) -> Vec<String> {
        let 固定 = [
            "--scene",
            起動時シーン,
            "--streaming",
            "--streaming-preload-radius",
            先読み半径,
            "--instance-stream-route",
            "--no-taa",
            "--benchmark-frames",
            フレーム数,
            "--report-draw-issue",
            "--report-gpu-times",
            "--report-sun-angle",
        ];
        let mut 引数一覧: Vec<String> = 固定.iter().map(|語| (*語).to_string()).collect();
        引数一覧.extend(["--time-of-day".to_string(), self.一日内時刻の秒().to_string()]);
        引数一覧.extend(self.条件.起動指定.iter().map(|語| (*語).to_string()));
        引数一覧.extend(["--asset-root".to_string(), self.アセットルート.to_string()]);
        引数一覧.extend(["--shader-source".to_string(), self.シェーダー入口.to_string()]);
        let 上限 = 上限バイト数.to_string();
        引数一覧.extend(["--streaming-ram-limit".to_string(), 上限.clone()]);
        引数一覧.extend(["--streaming-vram-limit".to_string(), 上限]);
        引数一覧
    }
}
