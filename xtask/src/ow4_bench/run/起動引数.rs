//! @explain @purpose 1回の計測実行がアプリへ渡す引数の並びを組む工程。受け取るのはアセットルートとシェーダー入口と
//! ストリーミングの上限と計測条件、返すのは語の並びである。
//!
//! 検収の共通語彙の`アプリの起動指定`を通さないのは、この実行だけがメモリの周期採取を挟むためである。
//! 採取は子プロセスの生存中に標本を採るため、起動のセッション型が持つ「走らせて終わりを待つ」の形に収まらない。
//! 採取の器が起動の器へ寄るまで、この並びはここが持つ。

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::super::condition::計測条件;
use super::super::{フレーム数, 上限バイト数, 先読み半径, 起動時シーンの名前};

impl 計測条件 {
    pub(super) fn to計測の引数(&self, アセットルート: &絶対ディレクトリパス, シェーダー入口: &絶対ファイルパス, 上限: &str) -> Vec<String> {
        let 固定 = [
            "--scene",
            起動時シーンの名前,
            "--streaming",
            "--streaming-preload-radius",
            先読み半径,
            "--instance-stream-route",
            "--benchmark-frames",
            フレーム数,
            "--report-streaming-summary",
            "--report-memory",
            "--report-draw-issue",
            "--report-instance-sections",
            "--report-gpu-times",
            "--report-frame-times",
            "--no-taa",
        ];
        let mut 引数一覧: Vec<String> = 固定.iter().map(|語| (*語).to_string()).collect();
        引数一覧.extend(self.描画.to起動指定().iter().map(|語| (*語).to_string()));
        引数一覧.extend(self.時刻の起動指定());
        引数一覧.extend(self.シャドウ.起動指定());
        引数一覧.extend(["--asset-root".to_string(), アセットルート.to_string()]);
        引数一覧.extend(["--shader-source".to_string(), シェーダー入口.to_string()]);
        引数一覧.extend(["--streaming-ram-limit".to_string(), 上限.to_string()]);
        引数一覧.extend(["--streaming-vram-limit".to_string(), 上限.to_string()]);
        引数一覧
    }
}

/// @explain この計測が使う上限バイト数。RAMとVRAMの両方へ同じ値を渡す。
pub(super) fn 上限の文字列() -> String {
    上限バイト数.to_string()
}
