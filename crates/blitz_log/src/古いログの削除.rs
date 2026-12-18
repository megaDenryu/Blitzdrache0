// @explain ログのディレクトリと今回のログのパスを受け取り、製品・今回・廃止した開発用の先頭に当たるログを、起動ごとにまとめて整理する。
use std::collections::BTreeMap;

use blitz_file::{ディレクトリの中の項目, 絶対ファイルパス};

use crate::開発用の起動のログ名の先頭def::廃止した開発用のログ名の先頭LIST;
use crate::{ログの1件, ログのディレクトリのパス, ログの出力元, ログの起動Kind, ログの重要度, 起動ごとのログ名};

const ログ名の先頭ごとに残す起動の数: usize = 20;

impl ログのディレクトリのパス {
    pub(crate) fn 古いログを消す(&self, 今回のログ: &絶対ファイルパス, 出力元: &ログの出力元) {
        let 今回のファイル名 = 今回のログ.名前の表記();
        let Some((今回のログ名の先頭, 今回の起動名)) = 起動ごとのログ名::from既存ファイルの名前(&今回のファイル名) else {
            return;
        };
        let 項目list = match self.このディレクトリ().try_中身を並べる() {
            Ok(項目list) => 項目list,
            Err(理由) => {
                ログの1件::from内容(出力元, ログの重要度::警告, format_args!("古いログを消せなかった: {理由}")).print標準エラーへ写すログの1件();
                return;
            }
        };
        let mut ログ名の先頭ごとの起動map = BTreeMap::<&str, BTreeMap<起動ごとのログ名, Vec<&絶対ファイルパス>>>::new();
        for &先頭の文字列 in ログの起動Kind::製品のログ名の先頭LIST.iter().chain(廃止した開発用のログ名の先頭LIST) {
            ログ名の先頭ごとの起動map.insert(先頭の文字列, BTreeMap::new());
        }
        ログ名の先頭ごとの起動map.entry(今回のログ名の先頭.文字列()).or_default();
        for 項目 in &項目list {
            if let ディレクトリの中の項目::ファイル(ファイル) = 項目 {
                let ファイル名 = ファイル.名前の表記();
                if let Some((ログ名の先頭, 起動名)) = 起動ごとのログ名::from既存ファイルの名前(&ファイル名)
                    && let Some(起動ごとのファイルmap) = ログ名の先頭ごとの起動map.get_mut(ログ名の先頭.文字列())
                {
                    起動ごとのファイルmap.entry(起動名).or_default().push(ファイル);
                }
            }
        }
        for (先頭の文字列, mut 起動ごとのファイルmap) in ログ名の先頭ごとの起動map {
            let mut 残す起動の数 = ログ名の先頭ごとに残す起動の数;
            if 先頭の文字列 == 今回のログ名の先頭.文字列() {
                // @contract 同じ秒に21回以上の起動があっても、いま書いている起動の通常ログと panic のログを残す。
                起動ごとのファイルmap.remove(&今回の起動名);
                残す起動の数 -= 1;
            }
            if 廃止した開発用のログ名の先頭LIST.contains(&先頭の文字列) && !ログの起動Kind::製品のログ名の先頭LIST.contains(&先頭の文字列) {
                残す起動の数 = 0;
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
