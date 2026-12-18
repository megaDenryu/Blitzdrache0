//! @explain 版付きカタログのソース依存一覧と更新時刻を監視状態へ変換する。

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use blitz_engine::try_実行時形式からカタログを読む;
use blitz_file::絶対ファイルパス;

pub(super) struct 監視状態 {
    一覧: Vec<(PathBuf, Option<SystemTime>)>,
}

impl 監視状態 {
    /// @explain カタログのソース依存一覧はカタログの中身であり生のパスで持つため、更新時刻もその生のパスで見る。
    pub(super) fn try_読み込む(カタログ: &絶対ファイルパス) -> Result<Self, String> {
        let バイト列 = カタログ.try_readバイト列().map_err(|エラー| format!("{カタログ}: {エラー}"))?;
        let カタログ = try_実行時形式からカタログを読む(&バイト列).map_err(|エラー| エラー.to_string())?;
        let mut 重複排除 = HashSet::new();
        for (_, 項目) in カタログ.全項目を走査する() {
            重複排除.extend(項目.ソース依存一覧().iter().cloned());
        }
        let mut パス一覧: Vec<_> = 重複排除.into_iter().collect();
        パス一覧.sort();
        let 一覧 = パス一覧
            .into_iter()
            .map(|パス| {
                let 時刻 = 更新時刻(&パス);
                (パス, 時刻)
            })
            .collect();
        Ok(Self { 一覧 })
    }

    pub(super) fn 変更されたか(&self) -> bool {
        self.一覧.iter().any(|(パス, 記録)| 更新時刻(パス) != *記録)
    }

    pub(super) fn 件数(&self) -> usize {
        self.一覧.len()
    }
}

fn 更新時刻(パス: &Path) -> Option<SystemTime> {
    std::fs::metadata(パス).and_then(|値| 値.modified()).ok()
}
