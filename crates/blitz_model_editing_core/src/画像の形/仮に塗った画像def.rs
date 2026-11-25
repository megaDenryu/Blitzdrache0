//! 仮に塗った画像: 一筆のあいだ、両方の画面へ見せる仮の画素。画像の識別子と、色が変わった区画の位置から仮の区画の `Arc` への表の組。

use std::collections::BTreeMap;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{区画の位置, 画像の区画, 画像の識別子};

/// 仮に塗った画像とは、一筆のあいだに塗った画像の識別子と、元の区画から色が変わった区画の位置から仮の区画の `Arc` への表の組のことである。表に無い区画は、ファイルの画像の区画のままである。
/// 表示は、ファイルの画像の区画にこの表の区画を重ねて、前に送った区画と `Arc` の同一性で比べる。入力で画素が変わった区画は、新しい `Arc` になる(境目の契約の設計の判断1・判断15)。
/// 確定すると、一筆はこの表の区画の `Arc` をそのままコマンドへ入れるので、確定の後の比べで違う区画は無い。複製しても区画の `Arc` を共有するだけで、画素はコピーしない。
#[derive(Debug, Clone, PartialEq)]
pub struct 仮に塗った画像 {
    画像: 画像の識別子,
    仮の区画map: BTreeMap<区画の位置, Arc<画像の区画>>,
}

impl M不変Data for 仮に塗った画像 {}
impl MValueObject for 仮に塗った画像 {}

impl 仮に塗った画像 {
    /// 塗った画像の識別子。
    pub fn 画像(&self) -> 画像の識別子 {
        self.画像
    }

    /// 位置の仮の区画。その区画の色がまだ変わっていなければ無い。
    pub fn find仮の区画(&self, 位置: 区画の位置) -> Option<&Arc<画像の区画>> {
        self.仮の区画map.get(&位置)
    }

    /// 仮の区画を、位置の順(行を優先し、同じ行の中では列の昇順)に順に取り出す。
    pub fn iter仮の区画(&self) -> impl Iterator<Item = (区画の位置, &Arc<画像の区画>)> {
        self.仮の区画map.iter().map(|(位置, 区画)| (*位置, 区画))
    }

    // まだ1つも区画の色が変わっていない、画像の仮に塗った画像を作る。
    pub(super) fn from画像(画像: 画像の識別子) -> Self {
        Self { 画像, 仮の区画map: BTreeMap::new() }
    }

    // 塗った区画を差し替えた仮に塗った画像。ほかの区画の `Arc` は共有する。
    #[must_use]
    pub(super) fn with仮の区画を差し替えた(&self, 塗った区画list: Vec<(区画の位置, Arc<画像の区画>)>) -> Self {
        let mut 仮の区画map = self.仮の区画map.clone();
        仮の区画map.extend(塗った区画list);
        Self { 画像: self.画像, 仮の区画map }
    }

    // この値を使い切って、仮の区画の表にする。一筆を確定してコマンドにするときに使う。
    pub(super) fn into仮の区画map(self) -> BTreeMap<区画の位置, Arc<画像の区画>> {
        self.仮の区画map
    }
}
