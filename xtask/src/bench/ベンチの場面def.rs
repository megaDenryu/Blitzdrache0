//! @explain @see benchが描く場面。担当するのは、場面ごとに読む世界と、その世界の用意と、アプリへ渡す世界の選択肢を1か所で持つことである。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「性能の要求」2

use std::process::ExitCode;

use crate::acceptance::{アプリの起こし方, アプリの起動指定, 世界を読ませて報告を採る実行環境, 実行時アセットルート, 描画フレーム数, 検収シーン名};
use crate::verify::コード健康診断の出力ルート;

/// @coupled `cargo xtask bench <場面>`の値の文字列。コマンドカタログの選択肢と同じ文字列である。
const 既定の世界の引数: &str = "default";
const 地形の世界の引数: &str = "terrain";

const ヘルメットのシーン: 検収シーン名 = 検収シーン名::new("helmet");
const 地形の起点世界のシーン: 検収シーン名 = 検収シーン名::new("terrain_origin");
/// @purpose @contract 地形の世界は本番のストリーミングの経路でしか地面が現れない。先読み半径は2、RAMとVRAMの容量の上限は16MiBにする。
const 先読み半径: &str = "2";
const 容量上限バイト: &str = "16777216";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ベンチの場面 {
    既定の世界, // 標準サンプルのヘルメットと粒子を描く。`cargo xtask bench`が引数なしで描いてきた場面である
    地形の世界, // 地形の起点世界を本番のストリーミングで描く。空・時刻・時間再構成・自動露出・局所可視性補正は世界の宣言どおりに使う
}

impl ベンチの場面 {
    /// @purpose 引数が無ければ既定の世界を選ぶ。既定の世界の計測を、場面の引数を足す前と同じ指定のまま採り続けるためである。
    pub(crate) fn try_from引数(引数一覧: &[String]) -> Result<Self, ベンチの場面の指定Error> {
        match 引数一覧 {
            [] => Ok(Self::既定の世界),
            [引数] if 引数 == 既定の世界の引数 => Ok(Self::既定の世界),
            [引数] if 引数 == 地形の世界の引数 => Ok(Self::地形の世界),
            _ => Err(ベンチの場面の指定Error { 渡された引数: 引数一覧.join(" ") }),
        }
    }

    pub(crate) fn 呼び名(self) -> &'static str {
        match self {
            Self::既定の世界 => "既定の世界",
            Self::地形の世界 => "地形の世界",
        }
    }

    /// @explain 場面が読む世界を焼き、要る標本を取得する。失敗の理由は焼く工程と取得する工程が画面へ出している。
    pub(crate) fn 世界を用意できたか(self) -> bool {
        match self {
            Self::既定の世界 => crate::アセットの取得::標準サンプルを取得する() == ExitCode::SUCCESS && crate::アセットのコンパイル::既定を生成する(),
            Self::地形の世界 => crate::ソースアセットの生成::検証用ソースアセットを生成して成否を返す() && crate::アセットのコンパイル::地形世界を既定で生成する(),
        }
    }

    /// @purpose 既定の世界は読む世界フォルダーをアプリの既定へ任せる。既定の世界の文字列をxtaskへ写さないためである。
    pub(crate) fn 実行環境を作る(self, 起こし方: アプリの起こし方) -> 世界を読ませて報告を採る実行環境 {
        match self {
            Self::既定の世界 => 世界を読ませて報告を採る実行環境::世界フォルダーをアプリの既定に任せて作る(起こし方),
            Self::地形の世界 => {
                let 出力先 = コード健康診断の出力ルート::fromリポジトリのルート().出力先().地形の世界の実行時形式().このディレクトリ().clone();
                世界を読ませて報告を採る実行環境::new(起こし方, 実行時アセットルート::fromディレクトリ(出力先))
            }
        }
    }

    /// @explain 計測窓として描く起動の指定。世界の選択肢までを積み、報告の求めは呼び出し側が続けて足す。
    pub(crate) fn to起動指定(self, フレーム数: 描画フレーム数) -> アプリの起動指定 {
        self.世界の選択肢を足す(アプリの起動指定::fromシーンと計測の枚数(self.シーン(), フレーム数))
    }

    fn シーン(self) -> 検収シーン名 {
        match self {
            Self::既定の世界 => ヘルメットのシーン,
            Self::地形の世界 => 地形の起点世界のシーン,
        }
    }

    fn 世界の選択肢を足す(self, 指定: アプリの起動指定) -> アプリの起動指定 {
        match self {
            Self::既定の世界 => 指定.選択肢を足す("--particles"),
            Self::地形の世界 => 指定
                .選択肢を足す("--streaming")
                .値を持つ選択肢を足す("--streaming-preload-radius", 先読み半径)
                .値を持つ選択肢を足す("--streaming-ram-limit", 容量上限バイト)
                .値を持つ選択肢を足す("--streaming-vram-limit", 容量上限バイト),
        }
    }
}

/// @explain benchの場面の引数が、どの場面の文字列とも一致しなかったこと。
#[derive(Debug)]
pub(crate) struct ベンチの場面の指定Error {
    渡された引数: String,
}

impl std::error::Error for ベンチの場面の指定Error {}

impl std::fmt::Display for ベンチの場面の指定Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き手, "場面の引数「{}」を読めない(省くか、{既定の世界の引数}か{地形の世界の引数}を1つだけ渡す)", self.渡された引数)
    }
}
