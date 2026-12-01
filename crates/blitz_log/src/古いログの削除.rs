// ログのディレクトリと自分のファイルのパスを受け取り、製品の4つの表記と自分の表記について、起動ごとにファイルをまとめて古い起動のログを消す工程を持つ。
use std::collections::BTreeMap;

use blitz_file::{ディレクトリの中の項目, 絶対ファイルパス};

use crate::{ログの1件, ログのディレクトリのパス, ログの出力元, ログの起動Kind, ログの重要度, 起動ごとのログ名};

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
        let mut 表記ごとの起動map = BTreeMap::<&str, BTreeMap<起動ごとのログ名, Vec<&絶対ファイルパス>>>::new();
        for &表記 in ログの起動Kind::製品の表記の一覧 {
            表記ごとの起動map.insert(表記, BTreeMap::new());
        }
        表記ごとの起動map.entry(自分の表記.文字列()).or_default();
        for 項目 in &項目list {
            if let ディレクトリの中の項目::ファイル(ファイル) = 項目 {
                let ファイル名 = ファイル.名前の表記();
                if let Some((表記, 起動名)) = 起動ごとのログ名::from既存ファイルの名前(&ファイル名)
                    && let Some(起動ごとのファイルmap) = 表記ごとの起動map.get_mut(表記.文字列())
                {
                    起動ごとのファイルmap.entry(起動名).or_default().push(ファイル);
                }
            }
        }
        for (表記, mut 起動ごとのファイルmap) in 表記ごとの起動map {
            let mut 残す起動の数 = 表記ごとに残す起動の数;
            if 表記 == 自分の表記.文字列() {
                // 同じ秒に21以上の起動があっても、いま書いている起動の通常ログと panic のログを残す。
                起動ごとのファイルmap.remove(&自分の起動名);
                残す起動の数 -= 1;
            }
            for (_, ファイルlist) in 起動ごとのファイルmap.into_iter().rev().skip(残す起動の数) {
                for ファイル in ファイルlist {
                    if let Err(理由) = ファイル.try_消す() {
                        ログの1件::from内容(出力元, ログの重要度::警告, format_args!("古いログを消せなかった: {理由}")).print標準エラーへ写すログの1件();
                    }
                }
            }
        }
    }
}
