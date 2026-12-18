//! @explain @purpose @contract 1つのLOD組合せぶんの起動の指定。受け取るのは検査条件、返すのは実行環境へ渡す起動指定である。
//! 起こす手順そのものは検収の共通語彙の実行環境が持つ。
//!
//! 地形世界は空を持つ設定であるため、番兵背景の露出を数えるこの検査は空パスを明示的に外す。
//! 時間再構成は`--no-taa`で外す。この入口の判定がバイト一致に依るため、フレームをまたぐ混合が入ると前のフレームの残りが絵に混ざる。

use crate::acceptance::{アプリの起こし方, アプリの起動指定, 実行時アセットルート, 描画フレーム数, 描画検収の実行環境, 検収Error, 検収シーン名};
use blitz_file::絶対ディレクトリパス;

use super::cases::検査条件;
use crate::verify::コード健康診断の出力ルート;

const シーン名: 検収シーン名 = 検収シーン名::new("terrain_origin");
const フレーム数: 描画フレーム数 = 描画フレーム数::new(120);
const 先読み半径: &str = "2";
const 容量上限バイト: &str = "16777216";
const 背景と光を外す選択肢: [&str; 4] = ["--unlit", "--no-post", "--no-sky", "--no-taa"];

pub(super) fn try_実行環境を作る(出力ルート: &コード健康診断の出力ルート, 出力ディレクトリ: 絶対ディレクトリパス) -> Result<描画検収の実行環境, 検収Error> {
    描画検収の実行環境::try_new(
        アプリの起こし方::毎回cargoに構築させて起動する,
        実行時アセットルート::fromディレクトリ(出力ルート.出力先().地形の世界の実行時形式().このディレクトリ().clone()),
        出力ディレクトリ,
    )
}

impl 検査条件 {
    pub(super) fn to起動指定(&self) -> アプリの起動指定 {
        let (x1, z1) = self.一方;
        let (x2, z2) = self.他方;
        let 組の文字列 = [x1.to_string(), z1.to_string(), self.一方の詳細段.to_string(), x2.to_string(), z2.to_string(), self.他方の詳細段.to_string()];
        let 指定 = アプリの起動指定::fromシーンと枚数(シーン名, フレーム数)
            .選択肢を足す("--streaming")
            .値を持つ選択肢を足す("--streaming-preload-radius", 先読み半径)
            .値を持つ選択肢を足す("--streaming-ram-limit", 容量上限バイト)
            .値を持つ選択肢を足す("--streaming-vram-limit", 容量上限バイト)
            .選択肢をまとめて足す(&背景と光を外す選択肢)
            .選択肢を足す("--lod-crack-pair")
            .選択肢をまとめて足す(&組の文字列.each_ref().map(String::as_str));
        let Some((欠落x, 欠落z)) = self.欠落 else {
            return 指定;
        };
        指定.選択肢を足す("--lod-crack-missing").選択肢をまとめて足す(&[欠落x.to_string().as_str(), 欠落z.to_string().as_str()])
    }
}
