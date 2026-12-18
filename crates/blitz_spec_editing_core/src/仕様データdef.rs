//! @explain @see 仕様データ: 仕様編集の編集ファイル。仕様シートの List を、確認済みの形(欄の有無と種類)で持つ。
//! 層3の `編集できるファイル` と `保存できるファイル` の実装は、トレイトの実装を1トレイトにつき1ファイルに置く規約(`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の条1)に従い、子のファイルへ分ける。
//! クレートの外(Web の道具の通信の変換)は、仕様シートの型の作り方と読み出しだけで仕様データを作り、読む。保存の形のバージョンは、保存の形(`保存の形def.rs`)の内側に閉じる。

#[path = "仕様データdef/保存できるファイルの実装.rs"]
mod 保存できるファイルの実装;
#[path = "仕様データdef/編集できるファイルの実装.rs"]
mod 編集できるファイルの実装;

use blitz_design::{MModelState, M不変Data};
use blitz_editor_core::ファイルの拡張子;

use crate::仕様シートdef::仕様シート;
use crate::保存の形def::仕様データの点を除いた拡張子;

/// @contract 仕様データとは、仕様編集の編集ファイルであり、確認済みの仕様シートの List のことである。シートの数は0でもよい。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様データ {
    シートlist: Vec<仕様シート>,
}

impl M不変Data for 仕様データ {}
impl MModelState for 仕様データ {}

impl Default for 仕様データ {
    /// @explain 新しい編集ファイルの中身。最初の1枚のシートだけを持つ。
    fn default() -> Self {
        Self::new(vec![仕様シート::最初の1枚()])
    }
}

impl 仕様データ {
    /// @explain 仕様データのファイルに付ける拡張子。プロジェクトの中身のファイルの種類の判定と、保存先へ拡張子を補うときに使う。
    pub const 保存先の拡張子: ファイルの拡張子 = ファイルの拡張子::new(仕様データの点を除いた拡張子);

    /// @contract 仕様シートの List から作る。仕様シートの型が形を保証するため、失敗しない。
    pub fn new(シートlist: Vec<仕様シート>) -> Self {
        Self { シートlist }
    }

    pub fn シートlist(&self) -> &[仕様シート] {
        &self.シートlist
    }
}
