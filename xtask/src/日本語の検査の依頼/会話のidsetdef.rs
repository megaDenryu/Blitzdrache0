//! 会話のidSet: ある時点で agy の会話の置き場に在った会話の識別子の集まり。呼び出しの前に在った会話を覚えておき、呼び出しの後に増えた会話を見分けるために使う。

use std::collections::BTreeSet;

use super::会話のiddef::会話のid;

/// 会話の識別子の重複のない集まり。
pub(crate) struct 会話のidSet(BTreeSet<会話のid>);

impl FromIterator<会話のid> for 会話のidSet {
    fn from_iter<反復子: IntoIterator<Item = 会話のid>>(一覧: 反復子) -> Self {
        Self(一覧.into_iter().collect())
    }
}

impl 会話のidSet {
    /// 会話がこの集まりに在るか。
    pub(crate) fn 含むか(&self, 会話: &会話のid) -> bool {
        self.0.contains(会話)
    }
}
