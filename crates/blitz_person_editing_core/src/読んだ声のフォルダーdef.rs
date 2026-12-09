//! 読んだ声のフォルダー: 声のフォルダーの全部のファイルを読み、名前と形を確認し終えた、台詞の識別子ごとの音の波形。

use std::collections::BTreeMap;

use blitz_audio::音の波形;
use blitz_design::{MValueObject, M不変Data};
use blitz_rpg_conversation::台詞の識別子;

/// 読んだ声のフォルダーとは、声のフォルダーの直下の `wav` のファイルを全部読み、名前が台詞の識別子で、中身が音の波形であると確認し終えた、台詞の識別子から音の波形を参照できる値のことである。声のフォルダーが無いか、声が0件なら、声の無いフォルダーである。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct 読んだ声のフォルダー {
    声map: BTreeMap<台詞の識別子, 音の波形>,
}

impl M不変Data for 読んだ声のフォルダー {}
impl MValueObject for 読んだ声のフォルダー {}

impl 読んだ声のフォルダー {
    /// 声が1つも無いフォルダー。
    pub fn 声の無いフォルダー() -> Self {
        Self::default()
    }

    // 名前と形の確認は、呼ぶ側が済ませている。
    pub(crate) fn from確認済みの声map(声map: BTreeMap<台詞の識別子, 音の波形>) -> Self {
        Self { 声map }
    }

    /// 台詞の識別子に対応する音の波形を返す。無ければ `None` を返す。
    pub fn find声(&self, 台詞: &台詞の識別子) -> Option<&音の波形> {
        self.声map.get(台詞)
    }
}
