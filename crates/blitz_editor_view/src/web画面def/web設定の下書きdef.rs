//! @explain @purpose Web設定の下書き: Web の画面のパネルで利用者が書き換えている途中の設定。選んでいる待ち受け範囲を、当てるまでは設定にせず、そのまま持つ。
//! 作られた元の設定を持つ。層6の希望の設定が元の設定と違うとき、パネルは下書きを作り直す。

use super::web配信の設定def::{Web配信の待ち受け範囲, Web配信の設定};

pub(super) struct Web設定の下書き {
    元の設定: Web配信の設定,
    範囲: Web配信の待ち受け範囲,
}

impl Web設定の下書き {
    pub(super) fn from設定(設定: &Web配信の設定) -> Self {
        Self {
            元の設定: *設定, 範囲: 設定.範囲()
        }
    }

    pub(super) fn 元の設定(&self) -> &Web配信の設定 {
        &self.元の設定
    }

    pub(super) fn to設定(&self) -> Web配信の設定 {
        Web配信の設定::from範囲(self.範囲)
    }

    pub(super) fn 範囲を選ぶ(&mut self, 範囲: Web配信の待ち受け範囲) {
        self.範囲 = 範囲;
    }

    pub(super) fn 範囲(&self) -> Web配信の待ち受け範囲 {
        self.範囲
    }
}
