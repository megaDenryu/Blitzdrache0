//! @explain @contract @coupled 描画するプレハブの版Map: 今描画に使えるプレハブについて、アセットの識別子から、描画アセットの版を探す表。シーン構造の展開が、参照先のファイルを探すことと、チャンクの展開を作った元が今と同じかを比べることに使う。
//! 同じアセットのプレハブが2つ開いていれば、先に開いたものを残す。参照先のプレハブの表(`参照先のプレハブの表::fromプレハブlist`)と同じ決まりである。

use std::collections::BTreeMap;

use blitz_editor_core::{アセットの識別子, 描画アセットの版, 開いているファイルの管理};
use blitz_prefab_editing_core::プレハブ;

/// @proof @purpose 描画するプレハブの版Mapとは、アセットの識別子から、そのアセットのプレハブの描画アセットの版への表のことである。1回の展開のあいだだけ持つため、設計解釈マーカーを付けない。
pub(super) struct 描画するプレハブの版Map {
    更新番号map: BTreeMap<アセットの識別子, 描画アセットの版>,
}

impl 描画するプレハブの版Map {
    pub(super) fn from開いているファイルの管理(管理: &開いているファイルの管理) -> Self {
        let mut 更新番号map = BTreeMap::new();
        for (版, プレハブ) in 管理.iter描画用のアセット::<プレハブ>() {
            更新番号map.entry(プレハブ.アセットの識別子()).or_insert(版);
        }
        Self { 更新番号map }
    }

    /// @explain @contract そのアセットのプレハブの、描画アセットの版。開いていなければ None を返す。
    pub(super) fn find版(&self, アセット: アセットの識別子) -> Option<描画アセットの版> {
        self.更新番号map.get(&アセット).copied()
    }
}
