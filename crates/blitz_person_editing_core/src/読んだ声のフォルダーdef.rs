//! @explain @contract 読んだ声のフォルダー: 目録の全部の声のファイルの名前と形を確認し終えた、台詞の識別子ごとの声のファイル。
//!
//! 波形を持つのは、今回の読み込みで中身を読んだファイルだけである。前回の読み込みで全部を検査できた目録と大きさと最終更新時刻が同じファイルは、検査済みとみなして波形を持たず、波形が要る側が `読んだ声のファイル::try_read音の波形` で読む。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_rpg_conversation::台詞の識別子;

use crate::読んだ声のファイルdef::読んだ声のファイル;
use crate::{声のフォルダーの目録, 声の読み込み基準};

/// @explain @contract 読んだ声のフォルダーとは、声のフォルダーの目録に載った全部の `wav` のファイルについて、名前が台詞の識別子で、中身が音の波形である(今回の読み込みで読んだか、前回の読み込みで検査済みである)と確認し終えた、台詞の識別子から声のファイルを参照できる値のことである。中身を読んだファイルの波形だけを持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 読んだ声のフォルダー {
    目録: 声のフォルダーの目録,
    声map: BTreeMap<台詞の識別子, 読んだ声のファイル>,
}

impl M不変Data for 読んだ声のフォルダー {}
impl MValueObject for 読んだ声のフォルダー {}

impl 読んだ声のフォルダー {
    // @contract @coupled 名前と形の確認は、呼ぶ側が済ませている。声map は目録に載ったファイルだけを持つ。
    pub(crate) fn from目録と確認済みの声map(目録: 声のフォルダーの目録, 声map: BTreeMap<台詞の識別子, 読んだ声のファイル>) -> Self {
        Self { 目録, 声map }
    }

    /// @explain @contract この読み込みが成功した目録から作る、次の読み込み基準。次の読み込みは、この目録と大きさと最終更新時刻が同じファイルを、検査済みとみなす。
    pub fn to次の読み込み基準(&self) -> 声の読み込み基準 {
        声の読み込み基準::from検査が通った目録(self.目録.clone())
    }

    /// @explain 台詞の声のファイル。目録にそのファイルが無ければ `None` を返す。
    pub fn find声のファイル(&self, 台詞: &台詞の識別子) -> Option<&読んだ声のファイル> {
        self.声map.get(台詞)
    }
}
