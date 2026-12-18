//! @explain 延ばしている台形List。

use super::塗る台形;

// @explain @purpose 延ばしている台形Listとは、高さの区間を上から順に見るあいだ、すぐ下の区間へ延ばせる見込みのある塗る台形の列のことである。
// 左右の辺が同じ台形が下の区間にあれば、新しく作らず下へ延ばす。区間ごとに書き換えるので、設計解釈マーカーを付けない。
#[derive(Debug, Default)]
pub(super) struct 延ばしている台形List {
    台形list: Vec<塗る台形>,
}

impl 延ばしている台形List {
    // @explain 1つの区間の台形をつなぐ。左右の辺が同じ台形は下へ延ばし、同じ辺の台形が下に無かった台形を閉じて返す。
    pub(super) fn 区間の台形をつなぐ(&mut self, 区間の台形list: &[塗る台形]) -> Vec<塗る台形> {
        let mut 続かない台形list = std::mem::take(&mut self.台形list);
        self.台形list = 区間の台形list
            .iter()
            .map(|台形| match 続かない台形list.iter().position(|上の台形| 上の台形.同じ辺か(台形)) {
                Some(番号) => 続かない台形list.swap_remove(番号).with下へ延ばした区間(台形),
                None => *台形,
            })
            .collect();
        続かない台形list
    }

    // @explain 最後の区間を見た後に残った台形を、全部閉じて返す。
    pub(super) fn into閉じた台形list(self) -> Vec<塗る台形> {
        self.台形list
    }
}
