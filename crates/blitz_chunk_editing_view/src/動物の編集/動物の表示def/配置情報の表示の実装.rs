//! @contract @explain @see 動物の表示の、配置情報の表示のトレイトの実装。世界のすべての動物を映し、持ち主の道具は動物の道具である。動物はチャンクに属さないため、映す範囲の外の選んでいる物を持たず、選んでも編集中のチャンクを替えない(既定の実装のまま)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「種類ごとの配置情報格納先と拡張」の5と「動物」の7。

use blitz_chunk_editing_core::{世界のファイル, 動物の識別子, 動物の配置情報格納先, 編集中のチャンク, 配置情報格納先};
use blitz_editor_view::道具の名乗り;

use super::super::{動物の名乗り, 動物の箱};
use super::動物の表示;
use crate::{表示を持つ識別子, 配置情報の箱List, 配置情報の表示};

impl 配置情報の表示 for 動物の表示 {
    type 識別子 = 動物の識別子;
    type 箱 = 動物の箱;

    const 持ち主の道具の名乗り: 道具の名乗り = 動物の名乗り;

    fn 箱list(&self) -> &配置情報の箱List<動物の識別子, 動物の箱> {
        &self.箱list
    }

    fn 箱listmut(&mut self) -> &mut 配置情報の箱List<動物の識別子, 動物の箱> {
        &mut self.箱list
    }

    fn ファイルに合わせる(&mut self, ファイル: Option<&世界のファイル>, _編集中: Option<編集中のチャンク>, _選んでいる: Option<&動物の識別子>) {
        self.箱list = match ファイル {
            Some(ファイル) => 配置情報の箱List::from配置情報(動物の配置情報格納先::from世界のファイル(ファイル).配置情報list(), None, ファイル.高さの格子()),
            None => 配置情報の箱List::default(),
        };
    }
}

impl 表示を持つ識別子 for 動物の識別子 {
    type 表示 = 動物の表示;
}
