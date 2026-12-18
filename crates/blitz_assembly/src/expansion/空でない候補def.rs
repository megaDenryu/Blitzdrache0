#[derive(Debug, Clone, PartialEq)]
pub(super) struct 空でない候補<候補> {
    先頭: 候補,
    残り: Vec<候補>,
}

impl<候補> 空でない候補<候補> {
    pub(super) fn from候補の列(候補の列: Vec<候補>) -> Option<Self> {
        let mut 候補の列 = 候補の列.into_iter();
        let 先頭 = 候補の列.next()?;
        Some(Self { 先頭, 残り: 候補の列.collect() })
    }

    /// @explain 件数で0以上1未満を等分し、値が入る区間の候補を返す。
    pub(super) fn find候補(&self, 零以上一未満: f32) -> &候補 {
        let 件数 = to小数(self.残り.len() + 1);
        let 前から順の候補 = std::iter::once(&self.先頭).chain(&self.残り);
        for (添字, 候補) in 前から順の候補.enumerate() {
            if 零以上一未満 < to小数(添字 + 1) / 件数 {
                return 候補;
            }
        }
        self.最後の候補()
    }

    fn 最後の候補(&self) -> &候補 {
        self.残り.last().unwrap_or(&self.先頭)
    }
}

// @explain @purpose @contract 添字を`as`で小数から整数へ縮めず、区間の上の境界と比べて進む。`as`による縮小変換を規約が禁じ、標準ライブラリに型付きの変換が無いためである。
fn to小数(値: usize) -> f32 {
    u16::try_from(値).map_or(f32::from(u16::MAX), f32::from)
}
