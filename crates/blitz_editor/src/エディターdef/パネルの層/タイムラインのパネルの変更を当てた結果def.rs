//! タイムラインのパネルの変更を当てた結果: タイムラインのパネルの持ち主が、描画1回の木が発した変更を全部当てた後に、エディターへ返す値。
//! 持ち主は帯と宛先の文書と再描画の予定を知らないため、帯へ出す知らせの列と、宛先にする文書と、描画を1回求めるかを値で返す。エディターは、この値を後始末の並び(`into後始末list`)へ変えて行う。宛先にする文書は、持ち主が置き場で確かめた文書である。
//! 参照: `_doc/設計/演出のタイムラインの実装の設計/エディターへの配線の境目.md`。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;

use super::super::部品が求める後始末def::部品が求める後始末Command;
use super::super::部品が求める後始末listdef::部品が求める後始末List;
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

impl タイムラインのパネルの変更を当てたResult {
    /// 知らせの列と宛先にする文書と描画を求めるかから作る。
    pub(in super::super) fn from知らせと宛先と描画(知らせlist: Vec<帯へ出す知らせCommand>, 宛先にする文書: Option<開いている編集ファイルの識別子>, 描画を求めるか: bool) -> Self {
        Self {
            知らせlist, 宛先にする文書, 描画を求めるか
        }
    }

    /// エディターが続けて行う後始末の並び。出た順に知らせを帯へ出し、パネルが映す文書が別の文書へ替わったならその文書を宛先の文書にし(説明書「2.10 操作中のパネル」の「パネルが映しているタイムライン」が新しい文書になるため)、パネルの値が変わったか求める操作を1つでも当てたなら直ちに描画を1回求める。
    pub(in super::super) fn into後始末list(self) -> 部品が求める後始末List {
        let 宛先 = self.宛先にする文書.map(部品が求める後始末Command::宛先を置き場の文書にする);
        let 描画 = self.描画を求めるか.then_some(部品が求める後始末Command::直ちに描画を求める);
        self.知らせlist.into_iter().map(部品が求める後始末Command::帯へ知らせる).chain(宛先).chain(描画).collect()
    }
}
