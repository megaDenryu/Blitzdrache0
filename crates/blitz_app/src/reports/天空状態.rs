//! 天空状態表の報告。ウィンドウもレンダラーも作らず、代表時刻の天空状態を機械可読な行として標準出力へ出す。
//! これが空と太陽の設定の本番の呼び出し元であり、判定は`cargo xtask sky-state`がこの出力を読んで行う。
//! 検収が求める決定性と日境界の循環を出力から確かめられるよう、同じ代表時刻について4つの系列を出す。

#[path = "天空状態/報告error.rs"]
mod 報告error;
#[path = "天空状態/representative.rs"]
mod representative;
#[path = "天空状態/row.rs"]
mod row;

use std::process::ExitCode;

use blitz_engine::sky::{try_calc天空状態, 空と太陽の設定};
use blitz_engine::time::世界時刻;
use blitz_math::大域秒;

use 報告error::天空状態の報告Error;
use representative::代表時刻;

/// 同じ代表時刻について出す系列。再導出は決定性、前日と翌日は日境界の循環をそれぞれ確かめるためにある。
const 系列一覧: [(&str, f64); 4] = [("初回", 0.0), ("再導出", 0.0), ("前日", -1.0), ("翌日", 1.0)];

pub(crate) fn 天空状態表を出す() -> ExitCode {
    match try_報告する() {
        Ok(()) => ExitCode::SUCCESS,
        Err(誤り) => {
            eprintln!("天空状態報告に失敗した: {誤り}");
            ExitCode::FAILURE
        }
    }
}

fn try_報告する() -> Result<(), 天空状態の報告Error> {
    let 空と太陽の設定 = 空と太陽の設定::default();
    let 一日の秒数 = f64::from(空と太陽の設定.天球().一日の長さ().秒数().値());
    println!(
        "天空状態報告 一日の秒数={一日の秒数} 緯度度={} 太陽赤緯度={} 薄明帯の幅度={}",
        空と太陽の設定.天球().緯度().値().to_degrees(),
        空と太陽の設定.天球().太陽赤緯().値().to_degrees(),
        空と太陽の設定.昼夜().薄明帯の幅().値().to_degrees()
    );
    for 代表 in representative::try_代表時刻列を作る(空と太陽の設定.天球().一日の長さ())? {
        try_系列を出す(&代表, 一日の秒数, &空と太陽の設定)?;
    }
    Ok(())
}

fn try_系列を出す(代表: &代表時刻, 一日の秒数: f64, 空と太陽の設定: &空と太陽の設定) -> Result<(), 天空状態の報告Error> {
    for (系列, 日数) in 系列一覧 {
        let 時刻 = try_日をずらす(代表.時刻, 一日の秒数 * 日数)?;
        let 一日内時刻 = 時刻.try_一日内時刻へ(空と太陽の設定.天球().一日の長さ())?;
        let 状態 = try_calc天空状態(時刻, 空と太陽の設定)?;
        row::行を出す(系列, 代表.名前, 時刻, 一日内時刻, &状態);
    }
    Ok(())
}

fn try_日をずらす(時刻: 世界時刻, ずれ秒: f64) -> Result<世界時刻, 天空状態の報告Error> {
    Ok(時刻.try_進めた時刻(大域秒::new(ずれ秒))?)
}
