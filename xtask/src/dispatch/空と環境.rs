//! 空・環境系コマンドの割り当て。command_catalogの`sky_environment`分類と同じ範囲(空の描画・
//! 大気のベイク済み画像・遠方環境画像・間接照明の解析値突き合わせなど11件)を担当する。

use std::process::ExitCode;

use crate::{動きベクトル, 大気のベイク済み画像, 天空状態, 局所可視度, 時刻別の空, 時間再構成, 派生した環境, 空のベイク済み画像, 空の描画, 遠方環境, 間接照明の探針};

pub(super) fn 空環境コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "sky-draw" => Some(空の描画::空の描画を確認する()),
        "sky-state" => Some(天空状態::天空状態の導出を確認する()),
        "sky-lut" => Some(空のベイク済み画像::大気のベイク済み画像の更新を確認する(引数一覧)),
        "atmosphere-lut" => Some(大気のベイク済み画像::大気のベイク済み画像の生成を確認する()),
        "distant-environment" => Some(遠方環境::遠方環境画像の生成を確認する()),
        "derived-environment" => Some(派生した環境::派生表現の生成を確認する()),
        "indirect-probe" => Some(間接照明の探針::間接照明の解析値を突き合わせる()),
        "local-visibility" => Some(局所可視度::局所可視度を突き合わせる()),
        "motion-vector" => Some(動きベクトル::動きベクトルを確認する()),
        "temporal-reconstruction" => Some(時間再構成::時間再構成を確認する()),
        "sky-time" => Some(時刻別の空::時刻別の空を確認する()),
        _ => None,
    }
}
