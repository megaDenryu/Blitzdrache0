//! シェーダーディレクトリ内の.slangファイル群から最新の更新時刻を求める。
//! ホットリロードの監視対象を「エントリファイル単体」から「ディレクトリ内の
//! 全.slangファイル」へ拡張するための走査ロジック(importでpbr.slang等へ
//! 分割された関数群の変更も検知する必要があるため)。

use std::time::SystemTime;

use blitz_file::{ディレクトリの中の項目, 拡張子, 絶対ディレクトリパス};

/// 監視するシェーダーのソースの拡張子。
const シェーダーのソースの拡張子: 拡張子 = 拡張子::new("slang");

/// ディレクトリ直下の.slangファイルを走査し、最新の更新時刻を返す。
/// ディレクトリが読めない・対象ファイルが1つも無い場合は`None`。
pub(super) fn 最新更新時刻を取得する(ディレクトリ: &絶対ディレクトリパス) -> Option<SystemTime> {
    let 時刻一覧: Vec<SystemTime> = ディレクトリ
        .try_中身を並べる()
        .ok()?
        .into_iter()
        .filter_map(|項目| match 項目 {
            ディレクトリの中の項目::ファイル(ファイル) if ファイル.拡張子を持つか(シェーダーのソースの拡張子) => {
                ファイル.try_大きさと最終更新時刻を読む().ok().map(|大きさと時刻| 大きさと時刻.最終更新時刻())
            }
            ディレクトリの中の項目::ファイル(_) | ディレクトリの中の項目::ディレクトリ(_) => None,
        })
        .collect();
    calc最大値(&時刻一覧)
}

/// 時刻一覧から最大値を求める純粋ロジック(単体テスト対象)。
pub(super) fn calc最大値(時刻一覧: &[SystemTime]) -> Option<SystemTime> {
    時刻一覧.iter().copied().max()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn 空なら未設定を返す() {
        assert!(calc最大値(&[]).is_none());
    }

    #[test]
    fn 最も新しい時刻を返す() {
        let 基準 = SystemTime::UNIX_EPOCH;
        let 古い = 基準 + Duration::from_secs(10);
        let 新しい = 基準 + Duration::from_secs(20);
        let 結果 = calc最大値(&[古い, 新しい, 基準]).unwrap();
        assert_eq!(結果, 新しい);
    }

    #[test]
    fn 順序を入れ替えても最大値は変わらない() {
        let 基準 = SystemTime::UNIX_EPOCH;
        let a = 基準 + Duration::from_secs(5);
        let b = 基準 + Duration::from_secs(1);
        assert_eq!(calc最大値(&[a, b]), calc最大値(&[b, a]));
    }
}
