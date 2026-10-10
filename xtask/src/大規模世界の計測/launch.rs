//! 計測条件をblitz_appの起動引数へ写す、実計測と非GPU計画表示の共通境界。

use blitz_file::絶対ファイルパス;

use super::大規模世界の計測指定;

#[cfg(test)]
#[path = "launch/launch_tests.rs"]
mod launch_tests;

impl 大規模世界の計測指定 {
    pub(crate) fn to起動引数(&self, シェーダー入口: &絶対ファイルパス) -> Vec<String> {
        let mut 引数 = vec!["--scene".to_string(), self.シーン.文字列().to_string(), "--benchmark-frames".to_string(), self.フレーム数.to_string()];
        引数.extend(self.toストリーミング計測の起動引数(シェーダー入口));
        引数.extend(["--asset-root".to_string(), self.アセットルート.to_string()]);
        引数
    }

    pub(crate) fn toストリーミング計測の起動引数(&self, シェーダー入口: &絶対ファイルパス) -> Vec<String> {
        let mut 引数 = vec!["--streaming".to_string(), "--streaming-route".to_string()];
        値を足す(&mut 引数, "--streaming-preload-radius", self.先読み半径);
        値を足す(&mut 引数, "--streaming-ram-limit", self.ramの上限バイト数);
        値を足す(&mut 引数, "--streaming-vram-limit", self.vramの上限バイト数);
        値を足す(&mut 引数, "--streaming-loader-workers", self.ワーカー本数);
        値を足す(&mut 引数, "--streaming-request-capacity", self.要求容量);
        値を足す(&mut 引数, "--streaming-completion-capacity", self.完了容量);
        値を足す(&mut 引数, "--streaming-route-start-east-meters", self.始点東);
        値を足す(&mut 引数, "--streaming-route-start-south-meters", self.始点南);
        値を足す(&mut 引数, "--streaming-route-end-east-meters", self.終点東);
        値を足す(&mut 引数, "--streaming-route-end-south-meters", self.終点南);
        値を足す(&mut 引数, "--streaming-route-meters-per-frame", self.一フレーム移動量);
        引数.extend(
            [
                "--report-streaming-summary",
                "--report-memory",
                "--report-draw-issue",
                "--report-instance-sections",
                "--report-gpu-times",
                "--report-frame-times",
                "--no-taa",
            ]
            .map(str::to_string),
        );
        引数.extend(["--shader-source".to_string(), シェーダー入口.to_string()]);
        引数
    }
}

fn 値を足す(引数: &mut Vec<String>, 名前: &str, 値: impl ToString) {
    引数.extend([名前.to_string(), 値.to_string()]);
}
