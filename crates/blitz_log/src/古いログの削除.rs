use std::collections::BTreeMap;
use std::ffi::OsStr;

use blitz_file::{ディレクトリの中の項目, 絶対ファイルパス};

use crate::{ログの1件, ログのディレクトリのパス, ログの出力元, ログの重要度, 起動ごとのログ名};

const 表記ごとに残す起動の数: usize = 20;

impl ログのディレクトリのパス {
    pub(crate) fn 古いログを消す(&self, 自分: &絶対ファイルパス, 出力元: &ログの出力元) {
        let 自分のファイル名 = 自分.名前の表記();
        let Some((自分の表記, 自分の起動名)) = 起動ごとのログ名::from既存ファイルの名前(&自分のファイル名) else {
            return;
        };
        let 項目list = match self.このディレクトリ().try_中身を並べる() {
            Ok(項目list) => 項目list,
            Err(理由) => {
                ログの1件::from内容(出力元, ログの重要度::警告, format_args!("古いログを消せなかった: {理由}")).print標準エラーへ写すログの1件();
                return;
            }
        };
        let mut 起動ごとのファイルmap = BTreeMap::<起動ごとのログ名, Vec<&絶対ファイルパス>>::new();
        for 項目 in &項目list {
            // UTF-8 として読めない名前を置換すると、別の表記のファイルが削除対象に混ざりうる。
            if let ディレクトリの中の項目::ファイル(ファイル) = 項目
                && let Some(ファイル名) = ファイル.外部の道具へ渡すパス().file_name().and_then(OsStr::to_str)
                && let Some(名前) = 自分の表記.同じ表記の起動名(ファイル名)
            {
                起動ごとのファイルmap.entry(名前).or_default().push(ファイル);
            }
        }
        // 同じ秒に21以上の起動があっても、いま書いている起動の通常ログと panic のログを残す。
        起動ごとのファイルmap.remove(&自分の起動名);
        for (_, ファイルlist) in 起動ごとのファイルmap.into_iter().rev().skip(表記ごとに残す起動の数 - 1) {
            for ファイル in ファイルlist {
                if let Err(理由) = ファイル.try_消す() {
                    ログの1件::from内容(出力元, ログの重要度::警告, format_args!("古いログを消せなかった: {理由}")).print標準エラーへ写すログの1件();
                }
            }
        }
    }
}
