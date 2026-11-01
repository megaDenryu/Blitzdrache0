//! Webの未保存の保存: 閉じる確認と再生前の確認で共用する保存と名前の列挙。エディターの通知とWeb配信を対等に扱う工程である。
use std::time::Instant;

use blitz_editor_view::未保存のファイルの名前List;

use super::web配信def::Web配信;
use crate::エディターdef::エディター;

// 失敗をすべて帯へ知らせ、全部を保存できたかを返す。
pub(super) fn 全部保存して失敗が無いか(web配信: &mut Web配信, エディター: &mut エディター, 今: Instant) -> bool {
    let 失敗の並び = web配信.未保存の編集ファイルを全部保存する();
    失敗の並び.iter().for_each(|失敗| エディター.失敗を知らせる(失敗, 今));
    失敗の並び.is_empty()
}

// ネイティブの名前があれば先頭に置き、Webの保存先を続ける。
pub(super) fn 未保存のファイルの名前を並べる(ネイティブ: Option<String>, web配信: &Web配信) -> Option<未保存のファイルの名前List> {
    let web = web配信.未保存の編集ファイルの保存先の並び().into_iter().map(|保存先| 保存先.to_string());
    未保存のファイルの名前List::from並び(ネイティブ.into_iter().chain(web))
}
