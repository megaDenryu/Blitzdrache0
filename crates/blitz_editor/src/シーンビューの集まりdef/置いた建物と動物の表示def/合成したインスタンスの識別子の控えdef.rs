//! @explain @contract @purpose @see 合成したインスタンスの識別子の控え: 置いた建物か動物ごとに発行した、合成したインスタンスの識別子と、次に発行する番号を持つ値。
//! 識別子は、合成に成功した配置だけが持つ。配置ごとに1回だけ発行して持ち続け、どのチャンクの木でも重ならない(世界の木の表示が、識別子だけでインスタンスを探すため)。合成に失敗した配置は、識別子を捨てる(存在しないノードの識別子を、動かしている物として展開へ渡さないため)。消えた配置の識別子も捨て、番号は使い回さない。
//! 参照: `_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md` の判断5。

use std::collections::{BTreeMap, BTreeSet};

use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use super::置いた建物か動物の識別子;

/// @explain 合成したインスタンスの識別子の控えとは、置いた建物か動物ごとの、合成したインスタンスの識別子と、次に発行する番号の組のことである。世界のファイルが変わるたびに書き換えるため、設計解釈マーカーを付けない。
pub(super) struct 合成したインスタンスの識別子の控え {
    識別子map: BTreeMap<置いた建物か動物の識別子, ゲームオブジェクトの識別子>,
    次の番号: Option<u32>, // 使い切ったら無い。0 は根の番号なので 1 から発行する
}

impl Default for 合成したインスタンスの識別子の控え {
    fn default() -> Self {
        Self {
            識別子map: BTreeMap::new(), 次の番号: Some(1)
        }
    }
}

impl 合成したインスタンスの識別子の控え {
    /// @explain 置いた物の、合成したインスタンスの識別子。持っていなければ無い。
    pub(super) fn find識別子(&self, 物: &置いた建物か動物の識別子) -> Option<ゲームオブジェクトの識別子> {
        self.識別子map.get(物).copied()
    }

    /// @explain 次に発行する識別子。番号を使い切っていれば、木が発行できない最後の識別子である。合成した木へ、次に発行する識別子として渡す。
    pub(super) fn 次に発行する識別子(&self) -> ゲームオブジェクトの識別子 {
        ゲームオブジェクトの識別子::from番号(self.次の番号.unwrap_or(u32::MAX))
    }

    pub(super) fn 無くなった物を捨てる(&mut self, 今の物set: &BTreeSet<&置いた建物か動物の識別子>) {
        self.識別子map.retain(|物, _| 今の物set.contains(物));
    }

    /// @explain @contract 識別子をまだ持たない物に、次の番号から識別子を発行する。番号を使い切ったら、残りの物には発行しない(その物は箱で描かれる)。
    pub(super) fn 発行する<'物>(&mut self, 物list: impl Iterator<Item = &'物 置いた建物か動物の識別子>) {
        for 物 in 物list {
            if !self.識別子map.contains_key(物)
                && let Some(番号) = self.次の番号.filter(|番号| *番号 < u32::MAX)
            {
                self.識別子map.insert(物.clone(), ゲームオブジェクトの識別子::from番号(番号));
                self.次の番号 = 番号.checked_add(1);
            }
        }
    }

    /// @explain @purpose 合成できなかった物の識別子を捨てる。合成した木にノードが無いので、識別子だけを残さない。
    pub(super) fn 合成できなかった物を捨てる(&mut self, 物list: &[置いた建物か動物の識別子]) {
        for 物 in 物list {
            self.識別子map.remove(物);
        }
    }
}
