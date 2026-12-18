//! @explain @contract 参照先のプレハブの表: インスタンスのたどりが、アセットの識別子から参照先のプレハブを探す表。たどりはファイルを読まないので、呼ぶ側が作って渡す。画面は開いているファイルの管理から、書き出しは書き出しの参照先の表から作る。

use std::collections::BTreeMap;

use crate::{アセットの識別子, プレハブ};

/// @proof @contract 参照先のプレハブの表とは、アセットの識別子から、そのアセットを持つ借りたプレハブへの表のことである。プレハブを借りているため、設計解釈マーカーを付けない。既定の値は、空の表である。
#[derive(Debug, Clone, Default)]
pub struct 参照先のプレハブの表<'表> {
    プレハブmap: BTreeMap<アセットの識別子, &'表 プレハブ>,
}

impl<'表> 参照先のプレハブの表<'表> {
    /// @explain プレハブを並べた順に入れて作る。同じアセットの識別子のプレハブが2つ以上あれば、先に並べたものを返す。
    pub fn fromプレハブlist(プレハブlist: impl IntoIterator<Item = &'表 プレハブ>) -> Self {
        let mut プレハブmap = BTreeMap::new();
        for プレハブ in プレハブlist {
            プレハブmap.entry(プレハブ.アセットの識別子()).or_insert(プレハブ);
        }
        Self { プレハブmap }
    }

    /// @explain アセットの識別子を持つプレハブ。表に無ければ None を返す。
    pub fn findプレハブ(&self, アセット: アセットの識別子) -> Option<&'表 プレハブ> {
        self.プレハブmap.get(&アセット).copied()
    }
}
