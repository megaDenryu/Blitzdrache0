//! 宛先のファイルで行った操作の結果: 宛先のファイルが編集中のファイルのとき、宛先のファイルの持ち主が宛先のファイルが受ける操作(保存する・閉じる・履歴の操作)をその編集中のファイルで行い、エディターへ返す値。
//! 行ったことは、お知らせ欄への命令のList(エディターが後始末Listへ変える。`部品が求める後始末List::from編集中のファイルの知らせlist`)と、パネルを描き直すために求める再描画の要求である。宛先が世界のファイルのときは、この部品でなく世界のファイルの編集が受けるため、この値は作られない。

use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::再描画の要求;

use crate::お知らせ欄への命令def::お知らせ欄への命令;

/// 宛先のファイルで行った操作Resultとは、宛先のファイルの持ち主が宛先のファイルが受ける操作を編集中のファイルで行った結果の、お知らせ欄への命令のListと求める再描画の要求の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(in super::super) enum 宛先のファイルで行った操作Result {
    編集中のファイルで行った { 知らせlist: Vec<お知らせ欄への命令>, 求める再描画: 再描画の要求 },
}

impl M不変Data for 宛先のファイルで行った操作Result {}
impl MValueObject for 宛先のファイルで行った操作Result {}
impl MResult for 宛先のファイルで行った操作Result {}
