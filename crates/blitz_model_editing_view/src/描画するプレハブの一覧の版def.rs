//! @explain @coupled 予告とシーン構造の展開で共通の判定。何も替わらない描画では、一度でも読んだ保存内容を
//! 列挙せず、編集しているプレハブだけを順に比べる。参照先を探す優先順もこの順である。

use blitz_design::M共有される不変Data;
use blitz_editor_core::{描画の控えの版, 開いているファイルの管理, 開いている編集ファイルの識別子と更新番号};
use blitz_prefab_editing_core::プレハブ;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 描画するプレハブの一覧の版 {
    保存した内容: 描画の控えの版,
    編集している: Vec<開いている編集ファイルの識別子と更新番号>,
}

impl M共有される不変Data for 描画するプレハブの一覧の版 {}

impl 描画するプレハブの一覧の版 {
    pub(crate) fn from管理(管理: &開いているファイルの管理) -> Self {
        Self {
            保存した内容: 管理.描画の控えの版(),
            編集している: iter編集しているプレハブ(管理).collect(),
        }
    }

    pub(crate) fn 今と同じか(&self, 管理: &開いているファイルの管理) -> bool {
        self.保存した内容 == 管理.描画の控えの版() && iter編集しているプレハブ(管理).eq(self.編集している.iter().copied())
    }
}

fn iter編集しているプレハブ(管理: &開いているファイルの管理) -> impl Iterator<Item = 開いている編集ファイルの識別子と更新番号> {
    管理.開いているファイルlist().iterファイル().filter_map(|値| Some(値.as型付きの開いている編集ファイル::<プレハブ>()?.識別子と更新番号()))
}
