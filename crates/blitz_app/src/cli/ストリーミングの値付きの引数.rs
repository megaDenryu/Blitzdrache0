//! @explain ストリーミングの指定の値付き引数(固定経路・チャンク読込器・容量上限・先読み半径)を、型付きの起動設定へ反映する。

use std::slice::Iter;

use blitz_engine::チャンク読込設定;

use super::{ストリーミングの指定の解析Error, 値の引数::try_次の値を読む};
use blitz_running_world::固定経路起動設定;

pub(super) fn try_apply固定経路引数(設定: &mut 固定経路起動設定, 引数: &mut Iter<String>, 引数名: &str) -> Result<(), ストリーミングの指定の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, ストリーミングの指定の解析Error::固定経路不正)?;
    let メートル値 = 値.parse::<f64>().map_err(|エラー| ストリーミングの指定の解析Error::固定経路不正(format!("{引数名}: {エラー}")))?;
    if !メートル値.is_finite() {
        return Err(ストリーミングの指定の解析Error::固定経路不正(format!("{引数名}は有限値でなければならない")));
    }
    if 引数名 == "--streaming-route-meters-per-frame" && メートル値 <= 0.0 {
        return Err(ストリーミングの指定の解析Error::固定経路不正(format!("{引数名}は正でなければならない")));
    }
    match 引数名 {
        "--streaming-route-start-east-meters" => 設定.始点東メートル = メートル値,
        "--streaming-route-start-south-meters" => 設定.始点南メートル = メートル値,
        "--streaming-route-end-east-meters" => 設定.終点東メートル = メートル値,
        "--streaming-route-end-south-meters" => 設定.終点南メートル = メートル値,
        "--streaming-route-meters-per-frame" => 設定.一フレーム移動量メートル = メートル値,
        _ => return Err(ストリーミングの指定の解析Error::固定経路不正(format!("知らない引数である: {引数名}"))),
    }
    Ok(())
}

pub(super) fn try_apply読込引数(現在: チャンク読込設定, 引数: &mut Iter<String>, 引数名: &str) -> Result<チャンク読込設定, ストリーミングの指定の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, ストリーミングの指定の解析Error::チャンク読込設定不正)?;
    let 数 = 値.parse::<usize>().map_err(|エラー| ストリーミングの指定の解析Error::チャンク読込設定不正(format!("{引数名}: {エラー}")))?;
    let (ワーカー, 要求, 完了) = match 引数名 {
        "--streaming-loader-workers" => (数, 現在.要求キュー容量(), 現在.完了キュー容量()),
        "--streaming-request-capacity" => (現在.ワーカー本数(), 数, 現在.完了キュー容量()),
        "--streaming-completion-capacity" => (現在.ワーカー本数(), 現在.要求キュー容量(), 数),
        _ => {
            return Err(ストリーミングの指定の解析Error::チャンク読込設定不正(format!("知らない引数である: {引数名}")));
        }
    };
    チャンク読込設定::try_new(ワーカー, 要求, 完了).map_err(|エラー| ストリーミングの指定の解析Error::チャンク読込設定不正(エラー.to_string()))
}

/// @explain @contract `--streaming-ram-limit` `--streaming-vram-limit`のバイト数を読む。予算は1バイト以上でなければ生成できないため0を拒否する。
pub(super) fn try_parseストリーミングの上限(引数: &mut Iter<String>, 引数名: &str) -> Result<u64, ストリーミングの指定の解析Error> {
    let 値 = try_次の値を読む(引数, 引数名, ストリーミングの指定の解析Error::ストリーミング上限不正)?;
    let バイト数 = 値.parse::<u64>().map_err(|_| ストリーミングの指定の解析Error::ストリーミング上限不正(format!("{引数名}: {値}")))?;
    if バイト数 == 0 {
        return Err(ストリーミングの指定の解析Error::ストリーミング上限不正(format!("{引数名}は1以上でなければならない")));
    }
    Ok(バイト数)
}

pub(super) fn try_parse先読み半径(引数: &mut Iter<String>) -> Result<u8, ストリーミングの指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--streaming-preload-radius", ストリーミングの指定の解析Error::先読み半径不正)?;
    let 半径 = 値.parse::<u8>().map_err(|_| ストリーミングの指定の解析Error::先読み半径不正(値.clone()))?;
    if 半径 > 16 {
        return Err(ストリーミングの指定の解析Error::先読み半径不正(format!("上限16を超える: {半径}")));
    }
    Ok(半径)
}
