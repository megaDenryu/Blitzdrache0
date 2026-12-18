//! @explain @see 層3 が情報レベルのログ(`log`)へ前後を書く、利用者のファイルへの操作。保存・名前を付けて保存・読み直し・閉じる処理の前後の1行の形を、この型の1か所で決める。保存先の様子の移り変わりと調べられなかったことの1行は、この型でなく、調べる処理を持つ `保存先の様子の観測def.rs` が書く。
//! 書く所は処理が起きる所である。明示の保存と名前を付けて保存は、両方の道が通る `利用者のファイルの控えの持ち主::try_控えと比べて利用者のファイルを書く` が、頼んだ側が渡す区別(`明示の保存Kind`)で書き分ける。読み直し(履歴を捨てるもの)は種類付き開いているファイルが、パネルのファイルを閉じる処理は開いているファイルListが書く。
//! ログの1行の形は `[blitz_editor_core] <操作>を始める: <場所>`・`[blitz_editor_core] <操作>が済んだ: <場所>`・`[blitz_editor_core] <操作>ができなかった: <場所>: <理由>` である。場所は保存先の表示用の表記である。
//! 参照: `_doc/設計/開いているファイルが外で動いたときの扱いの実装の設計.md`「判断 E8」。

use std::fmt::Display;

use blitz_file::絶対ファイルパス;

// @explain 層3 がログへ前後を書く操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ログに書く操作 {
    保存,
    名前を付けて保存,
    読み直し,
    閉じる処理,
}

impl ログに書く操作 {
    pub(crate) fn print始めるログ(self, 場所: &絶対ファイルパス) {
        log::info!("[blitz_editor_core] {}を始める: {場所}", self.名前());
    }

    pub(crate) fn print済んだログ(self, 場所: &絶対ファイルパス) {
        log::info!("[blitz_editor_core] {}が済んだ: {場所}", self.名前());
    }

    // @explain 外で消されていた保存先を元の場所に作り直して書けたときの、済んだ後の1行。
    pub(crate) fn print元の場所に作り直して済んだログ(self, 場所: &絶対ファイルパス) {
        log::info!("[blitz_editor_core] {}が済んだ(元の場所に作り直した): {場所}", self.名前());
    }

    pub(crate) fn printできなかったログ(self, 場所: &絶対ファイルパス, 理由: &impl Display) {
        log::info!("[blitz_editor_core] {}ができなかった: {場所}: {理由}", self.名前());
    }

    fn 名前(self) -> &'static str {
        match self {
            Self::保存 => "保存",
            Self::名前を付けて保存 => "名前を付けて保存",
            Self::読み直し => "読み直し",
            Self::閉じる処理 => "閉じる処理",
        }
    }
}
