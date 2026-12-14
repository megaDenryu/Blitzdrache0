//! 再生が読む種類の名前List: 再生が、遊ぶ世界を作るために読むファイルの種類の名前を並べた値。再生を始める前に確認して保存するファイルの範囲(`確認対象のファイルの範囲::再生を始める前`)は、Web の変換を持つファイルと、この値の種類のファイルである。
//! 再生が読む種類をここ1か所で宣言するのは、確認と保存の側が、種類の名前を別の引数で受けたり、種類専用の入口を持ったりせずに、この値だけで範囲を決められるようにするためである。今は世界のファイルの種類だけである。
//! 参照: `_doc/設計/世界のファイルをほかの種類と対等なファイルにする実装の設計.md` の契約10。

use blitz_chunk_editing_core::世界のファイルの種類;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{ファイルの種類, ファイルの種類の名前};

/// 再生が読む種類の名前Listとは、再生が遊ぶ世界を作るために読むファイルの種類の名前を並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 再生が読む種類の名前List {
    名前list: Vec<ファイルの種類の名前>,
}

impl M不変Data for 再生が読む種類の名前List {}
impl MValueObject for 再生が読む種類の名前List {}

impl Default for 再生が読む種類の名前List {
    fn default() -> Self {
        Self {
            名前list: vec![世界のファイルの種類.種類の名前()],
        }
    }
}

impl 再生が読む種類の名前List {
    /// その種類の名前の種類を、再生が読むか。
    pub(crate) fn 含むか(&self, 種類の名前: &ファイルの種類の名前) -> bool {
        self.名前list.contains(種類の名前)
    }
}
