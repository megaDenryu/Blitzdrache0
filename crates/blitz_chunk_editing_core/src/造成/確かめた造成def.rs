//! @explain @contract 造成Commandを今のシーンのファイルで検査を終えた結果。検査するメソッドだけが作り、適用は取り消しの材料を作ってから押し当てる。

use blitz_design::{MValueObject, M不変Data};

use crate::{世界の高さの格子, 格子点の矩形, 造成Command, 造成の前の高さ};

/// @explain 確かめた造成とは、造成Commandを今のシーンのファイルで確かめ終えた結果のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 確かめた造成(造成Command);

impl M不変Data for 確かめた造成 {}
impl MValueObject for 確かめた造成 {}

impl 確かめた造成 {
    pub(crate) fn from確かめ終えたコマンド(コマンド: 造成Command) -> Self {
        Self(コマンド)
    }

    // @explain @contract @see 押し当ての列が覆う矩形の、押し当てる前の高さを取り消しの材料にコピーしてから、列を押し当てた格子を返す。
    // 矩形は押し当てごとの覆う矩形を合わせたものであり、書き換えうる格子点を全部含む。世界の格子の全体を複製しない(操作の契約8)。
    pub(crate) fn apply世界の高さの格子(self, 格子: 世界の高さの格子) -> (世界の高さの格子, 造成の前の高さ) {
        let 範囲 = self.0.範囲();
        let 矩形 = self
            .0
            .押し当ての列()
            .iter()
            .map(|押し当て| 格子点の矩形::押し当てが覆う矩形(&範囲, 押し当て))
            .reduce(|合わせた, 矩形| 合わせた.合わせた矩形(&矩形))
            .unwrap_or_else(|| panic!("造成のストロークは押し当てを1つ以上持つという不変条件が破られた"));
        let 前 = 造成の前の高さ::from矩形の高さ(格子.矩形の高さを切り出す(&矩形), 矩形);
        (self.0.apply世界の高さの格子(格子), 前)
    }
}
