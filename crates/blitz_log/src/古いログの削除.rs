// 入力はログのディレクトリと自分のパスであり、起動の種類ごとの保持規則に従って古いファイルを消す工程を持つ。
use std::collections::BTreeMap;
use std::time::SystemTime;

use blitz_file::{ディレクトリの中の項目, 絶対ファイルパス};

use crate::{ログの1件, ログのディレクトリのパス, ログの起動Kind, ログの重さ, 起動ごとのログ名};

const 種類ごとに残す起動の数: usize = 20;

impl ログのディレクトリのパス {
    pub(crate) fn 古いログを消す(&self, 自分: &絶対ファイルパス, 時刻: SystemTime, 場所: &str) {
        let 項目list = match self.このディレクトリ().try_中身を並べる() {
            Ok(項目list) => 項目list,
            Err(理由) => {
                ログの1件::from内容(時刻, ログの重さ::警告, 場所, format_args!("古いログを消せなかった: {理由}")).print標準エラーへ写す行();
                return;
            }
        };
        for 種類 in ログの起動Kind::iter全種類() {
            let mut 起動ごとのファイルmap = BTreeMap::<起動ごとのログ名, Vec<&絶対ファイルパス>>::new();
            for 項目 in &項目list {
                if let ディレクトリの中の項目::ファイル(ファイル) = 項目
                    && let Some(名前) = 起動ごとのログ名::from既存ファイルの名前(&ファイル.名前の表記(), 種類)
                {
                    起動ごとのファイルmap.entry(名前).or_default().push(ファイル);
                }
            }
            let mut 起動list: Vec<_> = 起動ごとのファイルmap.into_iter().rev().collect();
            // 同じ秒に21以上の起動があっても、いま作ったファイル自身を削除しない。
            if let Some(位置) = 起動list.iter().position(|(_, ファイルlist)| ファイルlist.contains(&自分)) {
                let 自分の起動 = 起動list.remove(位置);
                起動list.insert(0, 自分の起動);
            }
            for (_, ファイルlist) in 起動list.into_iter().skip(種類ごとに残す起動の数) {
                for ファイル in ファイルlist {
                    if let Err(理由) = ファイル.try_消す() {
                        ログの1件::from内容(時刻, ログの重さ::警告, 場所, format_args!("古いログを消せなかった: {理由}")).print標準エラーへ写す行();
                    }
                }
            }
        }
    }
}
