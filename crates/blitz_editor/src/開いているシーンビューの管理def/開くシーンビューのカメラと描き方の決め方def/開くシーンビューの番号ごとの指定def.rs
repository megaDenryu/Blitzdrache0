//! @explain @purpose @contract 開くシーンビューの番号ごとの指定: 新しく開くシーンビューの番号ごとの、保存したシーンビューの状態の表と、見本のシーンビューの指定の表の組。
//! 2つの表を1つの値にするのは、パネルの層から開くシーンビューのカメラと描き方の決め方まで、2つの表がいつも一緒に渡るためである。どちらの表を詰めるかは呼び出し側が決める。保存した状態の表は利用者ごとの設定を読む呼び出し側が、見本の指定の表は見本の木の値を渡す呼び出し側が詰め、どちらも渡さない揃えでは両方が空である。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{シーンビューの番号, 見本が置いたシーンビュー};

use super::{保存したシーンビューの状態, 見本のシーンビューの指定};

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct 開くシーンビューの番号ごとの指定 {
    保存した状態: BTreeMap<シーンビューの番号, 保存したシーンビューの状態>,
    見本の指定: BTreeMap<シーンビューの番号, 見本のシーンビューの指定>,
}

impl M不変Data for 開くシーンビューの番号ごとの指定 {}
impl MValueObject for 開くシーンビューの番号ごとの指定 {}

impl 開くシーンビューの番号ごとの指定 {
    pub(crate) fn new(保存した状態: BTreeMap<シーンビューの番号, 保存したシーンビューの状態>, 見本の指定: BTreeMap<シーンビューの番号, 見本のシーンビューの指定>) -> Self {
        Self { 保存した状態, 見本の指定 }
    }

    /// @explain 保存したシーンビューの状態の表から作る。見本の指定は無い。
    pub(crate) fn from保存した状態の表(保存した状態: BTreeMap<シーンビューの番号, 保存したシーンビューの状態>) -> Self {
        Self::new(保存した状態, BTreeMap::new())
    }

    /// @contract 見本が置いたシーンビューの列から作る。見え方を持つ(見本が新しく作る)シーンビューだけに見本の指定を詰め、見え方が無い(見本が残す)シーンビューは詰めない。見本は保存した状態を当てない。
    pub(crate) fn from見本が置いたシーンビュー(置いた: &[見本が置いたシーンビュー]) -> Self {
        let 見本の指定 = 置いた.iter().filter_map(|置いた| Some((置いた.番号(), 見本のシーンビューの指定::from見本が決めた見え方(置いた.見え方()?)))).collect();
        Self::new(BTreeMap::new(), 見本の指定)
    }

    pub(crate) fn 保存した状態(&self, 番号: シーンビューの番号) -> Option<&保存したシーンビューの状態> {
        self.保存した状態.get(&番号)
    }

    pub(crate) fn 見本の指定(&self, 番号: シーンビューの番号) -> Option<&見本のシーンビューの指定> {
        self.見本の指定.get(&番号)
    }
}
