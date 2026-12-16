//! ファイルごとの閉じている行: 木の一覧で利用者が閉じた行を、開いているファイルごとに覚える値。映すファイルを替えて戻っても、そのファイルで閉じていた行は閉じたままである。行の鍵はファイルごとに意味が違う(ゲームオブジェクトの識別子はファイルごとに発行する)ので、ファイルと組で持つ。
//! 閉じたファイルの行は、開いているファイルの管理に揃えるときに捨てる。開いている編集ファイルの識別子は順序を持たないので、表はハッシュで持つ。

use std::collections::{BTreeSet, HashMap};

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{開いているファイルの管理, 開いている編集ファイルの識別子};

use super::木の一覧の行の鍵def::木の一覧の行の鍵;

/// ファイルごとの閉じている行とは、開いているファイルごとの、利用者が閉じた行の鍵の集まりの表のことである。既定の値は、どの行も閉じていない値である。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ファイルごとの閉じている行<鍵> {
    閉じている行map: HashMap<開いている編集ファイルの識別子, BTreeSet<木の一覧の行の鍵<鍵>>>,
}

impl<鍵> Default for ファイルごとの閉じている行<鍵> {
    fn default() -> Self {
        Self { 閉じている行map: HashMap::new() }
    }
}

impl<鍵: Clone> M不変Data for ファイルごとの閉じている行<鍵> {}
impl<鍵: Clone + PartialEq> MValueObject for ファイルごとの閉じている行<鍵> {}

impl<鍵: Copy + Ord> ファイルごとの閉じている行<鍵> {
    /// そのファイルで、その行を閉じているか。
    pub(super) fn 閉じているか(&self, ファイル: 開いている編集ファイルの識別子, 行: 木の一覧の行の鍵<鍵>) -> bool {
        self.閉じている行map.get(&ファイル).is_some_and(|行set| 行set.contains(&行))
    }

    /// そのファイルの行の開閉を切り替えた値。閉じていれば開き、開いていれば閉じる。
    #[must_use]
    pub(super) fn with開閉を切り替えた値(&self, ファイル: 開いている編集ファイルの識別子, 行: 木の一覧の行の鍵<鍵>) -> Self {
        let mut 閉じている行map = self.閉じている行map.clone();
        let 行set = 閉じている行map.entry(ファイル).or_default();
        if !行set.remove(&行) {
            行set.insert(行);
        }
        Self { 閉じている行map }
    }

    /// そのファイルの行を開いた値。閉じていなければ何も変えない。名前の欄を出す行の祖先を、出すために開く。
    #[must_use]
    pub(super) fn with開いた値(&self, ファイル: 開いている編集ファイルの識別子, 行: 木の一覧の行の鍵<鍵>) -> Self {
        if !self.閉じているか(ファイル, 行) {
            return self.clone();
        }
        self.with開閉を切り替えた値(ファイル, 行)
    }

    /// 開いているファイルの管理で開いているファイルの行だけを残した値。閉じたファイルの行を持ち続けないためである。
    #[must_use]
    pub(super) fn with開いているファイルだけ残した値(&self, 開いているファイルの管理: &開いているファイルの管理) -> Self {
        let mut 閉じている行map = self.閉じている行map.clone();
        閉じている行map.retain(|ファイル, _| 開いているファイルの管理.開いているファイルlist().findファイル(*ファイル).is_some());
        Self { 閉じている行map }
    }
}
