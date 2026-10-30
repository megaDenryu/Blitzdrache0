use std::collections::BTreeMap;

use blitz_file::{ディレクトリの中の項目, 絶対ファイルパス};

use crate::ログの行::{formatログの行, 標準エラーへコピーする};
use crate::起動ごとのログ名def::起動ごとのログ名;
use crate::{ログのディレクトリのパス, ログの起動Kind, ログの重さ};

// 起動の種類ごとに、名前が保証する時刻の順で20起動分を残す。panicだけが残った起動も1つと数える。
pub(crate) fn 古いログを消す(置き場: &ログのディレクトリのパス, 自分: &絶対ファイルパス) {
    let 項目 = match 置き場.このディレクトリ().try_中身を並べる() {
        Ok(項目) => 項目,
        Err(理由) => {
            削除の失敗を知らせる(&理由);
            return;
        }
    };
    for 種類 in ログの起動Kind::全種類 {
        let mut 起動ごとのファイル = BTreeMap::<起動ごとのログ名, Vec<&絶対ファイルパス>>::new();
        for 項目 in &項目 {
            if let ディレクトリの中の項目::ファイル(ファイル) = 項目
                && let Some(名前) = 起動ごとのログ名::from既存ファイルの名前(&ファイル.名前の表記(), 種類)
            {
                起動ごとのファイル.entry(名前).or_default().push(ファイル);
            }
        }
        let mut 起動の並び: Vec<_> = 起動ごとのファイル.into_iter().rev().collect();
        // 同じ秒に21以上の起動があっても、いま作ったファイル自身を削除しない。
        if let Some(位置) = 起動の並び.iter().position(|(_, ファイル)| ファイル.contains(&自分)) {
            let 自分の起動 = 起動の並び.remove(位置);
            起動の並び.insert(0, 自分の起動);
        }
        for (_, ファイルの組) in 起動の並び.into_iter().skip(20) {
            for ファイル in ファイルの組 {
                if let Err(理由) = ファイル.try_消す() {
                    削除の失敗を知らせる(&理由);
                }
            }
        }
    }
}

fn 削除の失敗を知らせる(理由: &std::io::Error) {
    標準エラーへコピーする(&formatログの行(ログの重さ::警告, "blitz_log", format_args!("古いログを消せなかった: {理由}")));
}
