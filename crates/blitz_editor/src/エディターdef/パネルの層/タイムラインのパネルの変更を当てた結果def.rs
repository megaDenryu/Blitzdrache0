//! タイムラインのパネルの変更を当てた結果: タイムラインのパネルの持ち主が、描画1回の木が発した変更を全部当てた後に、エディターへ返す値。
//! 持ち主は帯と宛先の文書と再描画の予定を知らないため、帯へ出す知らせの列と、宛先にする文書と、描画を1回求めるかを値で返し、エディターがそれぞれへ渡す。
//! 参照: `_doc/設計/演出のタイムラインの実装の設計/エディターへの配線の境目.md`。

use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::再描画の要求;
use blitz_editor_core::開いている編集ファイルの識別子;

use crate::帯へ出す知らせdef::帯へ出す知らせCommand;

/// タイムラインのパネルの変更を当てたResultとは、変更を当てるあいだに出た帯へ出す知らせの列と、パネルが映す文書が別の文書へ替わったならその文書(宛先にする文書)と、パネルの値が変わったか求める操作を1つでも当てたかの組のことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub(in super::super) struct タイムラインのパネルの変更を当てたResult {
    知らせlist: Vec<帯へ出す知らせCommand>,
    宛先にする文書: Option<開いている編集ファイルの識別子>,
    描画を求めるか: bool,
}

impl M不変Data for タイムラインのパネルの変更を当てたResult {}
impl MValueObject for タイムラインのパネルの変更を当てたResult {}
impl MResult for タイムラインのパネルの変更を当てたResult {}

impl タイムラインのパネルの変更を当てたResult {
    /// 知らせの列と宛先にする文書と描画を求めるかから作る。
    pub(in super::super) fn from知らせと宛先と描画(知らせlist: Vec<帯へ出す知らせCommand>, 宛先にする文書: Option<開いている編集ファイルの識別子>, 描画を求めるか: bool) -> Self {
        Self { 知らせlist, 宛先にする文書, 描画を求めるか }
    }

    /// 変更を当てるあいだに出た、帯へ出す知らせの列(出た順)。
    pub(in super::super) fn 知らせlist(&self) -> &[帯へ出す知らせCommand] {
        &self.知らせlist
    }

    /// パネルが映す文書が別の文書へ替わったなら、その文書。説明書「2.10 操作中のパネル」の「パネルが映しているタイムライン」が新しい文書になるため、宛先の文書にする。
    pub(in super::super) fn 宛先にする文書(&self) -> Option<開いている編集ファイルの識別子> {
        self.宛先にする文書
    }

    /// パネルの値が変わったか、求める操作を1つでも当てたなら直ちに、そうでなければ要求なし。求めるのは描画1回である。
    pub(in super::super) fn 再描画の要求(&self) -> 再描画の要求 {
        if self.描画を求めるか { 再描画の要求::直ちに } else { 再描画の要求::要求なし }
    }
}
