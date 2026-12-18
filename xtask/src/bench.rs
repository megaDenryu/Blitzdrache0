//! @explain @see @purpose 評価軸3.4節の最小ベンチ入口: 固定の場面+固定カメラ(既定姿勢、入力なし)+
//! 固定フレーム数で`blitz_app`を実行し、パス別GPU時間とCPU側フレーム間隔分布を表示する。
//! スモークと同じ思想(繰り返す検証は資産化)で`cargo xtask bench`として登録する。
//! 参照: `_doc/計画/評価軸.md`「3.4 計測の再現性」。
//!
//! 場面は既定の世界(ヘルメットと粒子)と地形の世界の2つであり、`cargo xtask bench terrain`が地形の世界を描く。
//! 場面ごとの世界と選択肢は`ベンチの場面`が持つ。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「性能の要求」2
//!
//! 出力を捕まえずに画面へ流すのは、600フレーム走るあいだの進み具合を人がその場で見るためである。

#[path = "bench/ベンチの場面def.rs"]
mod ベンチの場面def;

pub(crate) use ベンチの場面def::ベンチの場面;

use std::process::ExitCode;

use crate::acceptance::{アプリの起こし方, アプリの起動指定, 描画フレーム数, 検収の実行名};

const フレーム数: 描画フレーム数 = 描画フレーム数::new(600);
/// @explain 計測の起動を構築済みのリリース版で起こす。
const 起こし方: アプリの起こし方 = アプリの起こし方::毎回cargoにリリース版を構築させて起動する;
const 報告を出させる選択肢: [&str; 3] = ["--report-gpu-times", "--report-frame-times", "--report-memory"];

/// @external @contract @purpose 実表示計測を有効にするかどうか。2つの計測条件を取り違えないよう、真偽値でなく型で持つ。
///
/// 注意: `あり`は`vkWaitForPresentKHR`が表示まで描画ループを止める条件であり、拡張の有効化も伴う。
/// 既存の性能時系列(M11以降)と比較する値は`なし`で採る。両条件の比較は交互実行で行うこと。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum 実表示計測 {
    なし,
    あり,
}

impl 実表示計測 {
    /// @explain その条件と場面の書き出しの基準名。条件と場面の組ごとに記録が同じ名前を取らないようにする。
    fn 実行名(self, 場面: ベンチの場面) -> 検収の実行名 {
        match (self, 場面) {
            (Self::なし, ベンチの場面::既定の世界) => 検収の実行名::from定数("bench"),
            (Self::なし, ベンチの場面::地形の世界) => 検収の実行名::from定数("bench_terrain"),
            (Self::あり, ベンチの場面::既定の世界) => 検収の実行名::from定数("bench_display_timing"),
            (Self::あり, ベンチの場面::地形の世界) => 検収の実行名::from定数("bench_terrain_display_timing"),
        }
    }

    fn to起動指定(self, 場面: ベンチの場面) -> アプリの起動指定 {
        let 指定 = 場面.to起動指定(フレーム数).選択肢をまとめて足す(&報告を出させる選択肢);
        match self {
            Self::なし => 指定,
            Self::あり => 指定.選択肢を足す("--report-display-timing"),
        }
    }
}

/// @explain 引数が無ければ既定の世界を、`terrain`なら地形の世界を描いて測る。
pub fn 固定の場面を計測する(引数一覧: &[String]) -> ExitCode {
    match ベンチの場面::try_from引数(引数一覧) {
        Ok(場面) => 条件を指定して実行する(場面, 実表示計測::なし),
        Err(エラー) => {
            eprintln!("[xtask] benchの{エラー}");
            ExitCode::FAILURE
        }
    }
}

pub fn 実表示計測つきで実行する() -> ExitCode {
    println!("[xtask] 注意: 実表示計測は表示まで描画ループを止めるため、フレームペーシングを変えうる条件である");
    println!("[xtask] 注意: 既存の性能時系列と比較する値は`cargo xtask bench`で採ること");
    条件を指定して実行する(ベンチの場面::既定の世界, 実表示計測::あり)
}

fn 条件を指定して実行する(場面: ベンチの場面, 実表示計測: 実表示計測) -> ExitCode {
    println!("[xtask] ベンチの場面({})の世界の用意", 場面.呼び名());
    if !場面.世界を用意できたか() {
        eprintln!("[xtask] benchの{}の世界を用意できなかった", 場面.呼び名());
        return ExitCode::FAILURE;
    }
    let 実行環境 = 場面.実行環境を作る(起こし方);
    match 実行環境.try_画面へ流したまま走らせる(実表示計測.実行名(場面), &実表示計測.to起動指定(場面)) {
        Ok(()) => {
            println!("[xtask] bench成功");
            ExitCode::SUCCESS
        }
        Err(エラー) => {
            eprintln!("[xtask] benchが失敗した: {エラー}");
            ExitCode::FAILURE
        }
    }
}
