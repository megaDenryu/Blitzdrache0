//! @purpose @explain シェーダーディレクトリ内の.slangファイル群から最新の更新時刻を求める。
//! ホットリロードの監視対象を「エントリファイル単体」から「ディレクトリ内の
//! 全.slangファイル」へ拡張するための走査ロジック(importでpbr.slang等へ
//! 分割された関数群の変更も検知する必要があるため)。

use std::time::SystemTime;

use blitz_file::{ディレクトリの中の項目, 拡張子, 絶対ディレクトリパス};

const シェーダーのソースの拡張子: 拡張子 = 拡張子::new("slang");

/// @explain ディレクトリ直下の.slangファイルを走査し、最新の更新時刻を返す。
/// ディレクトリが読めない・対象ファイルが1つも無い場合は`None`。
pub(super) fn 最新更新時刻を取得する(ディレクトリ: &絶対ディレクトリパス) -> Option<SystemTime> {
    let 時刻一覧: Vec<SystemTime> = ディレクトリ
        .try_中身を並べる()
        .ok()?
        .into_iter()
        .filter_map(|項目| match 項目 {
            ディレクトリの中の項目::ファイル(ファイル) if ファイル.この拡張子を持つか(シェーダーのソースの拡張子) => {
                ファイル.try_大きさと最終更新時刻を読む().ok().map(|大きさと時刻| 大きさと時刻.最終更新時刻())
            }
            ディレクトリの中の項目::ファイル(_) | ディレクトリの中の項目::ディレクトリ(_) => None,
        })
        .collect();
    calc最大値(&時刻一覧)
}

/// @explain 時刻一覧から最大値を求める純粋ロジック(単体テスト対象)。
pub(super) fn calc最大値(時刻一覧: &[SystemTime]) -> Option<SystemTime> {
    時刻一覧.iter().copied().max()
}
