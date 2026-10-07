//! 実行時形式の現行対象だけを残す清掃。

use std::collections::HashSet;
use std::ffi::OsString;

use blitz_engine::アセットID;

use super::実行時形式の出力ルート;
use crate::generation_ledger::生成台帳エラー;

impl 実行時形式の出力ルート {
    pub fn 生成物一式を削除する(&self) -> Result<(), 生成台帳エラー> {
        self.置き場.直下をすべて削除する()
    }

    pub fn 現行対象外を削除する(&self, id一覧: &[アセットID]) -> Result<(), 生成台帳エラー> {
        let mut 保持する名前: HashSet<OsString> = [self.宣言したパス.カタログ(), self.宣言したパス.チャンク目録()].into_iter().filter_map(直下の名前).collect();
        保持する名前.extend(id一覧.iter().map(|id| OsString::from(Self::アセットのファイル名(id))));
        self.置き場.指定外の直下を削除する(&保持する名前)
    }
}

// 注意: 宣言したファイルの名前を、まだパスの宣言へ移していない生成の出力ルートの清掃(名前の集合で比べる外部の道具)へ渡す境界である。
fn 直下の名前(ファイル: &blitz_file::絶対ファイルパス) -> Option<OsString> {
    ファイル.外部の道具へ渡すパス().file_name().map(OsString::from)
}
