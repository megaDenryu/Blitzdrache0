//! @purpose @contract 操作の可否: 操作の行とボタンと編集の部品を押せるかと、押せないときに利用者へ見せる理由の文。
//! 押せない理由の文は、編集の受け付けが答える文と、再生の入口が答える文で、同じ型(`押せない理由の文`)である。理由の型を2つ持つと、押せない見た目の説明へ出す所が2か所になるためである。
//! この型はクレートの外へ公開する。UI のカタログが、インスペクターの欄の木(`インスペクターの欄の木を表示に使う値から組む`)へ見本の可否を渡すためである。押せるのに理由を持つ組は、選択肢の形で作れない。

use std::borrow::Cow;

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{ノード, 付け足せる, 縦積み};

use crate::押せない理由の文;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 操作の可否 {
    押せる,
    /// @explain 押せない。理由の文を見せない(ファイルを開いていないなど、見た目と宣言の説明で足りる押せなさ)。
    押せない,
    /// @explain 理由の文を添えて押せない(編集の受け付けが受け付けないなど)。
    理由を添えて押せない(押せない理由の文),
}
impl M不変Data for 操作の可否 {}
impl MValueObject for 操作の可否 {}

impl 操作の可否 {
    // @explain 押せるか。
    pub(crate) fn 押せるか(&self) -> bool {
        matches!(self, Self::押せる)
    }

    // @explain 理由の文があれば、説明の頭に「理由: 」として添えた説明を返す。理由が無ければ説明のままである。
    pub(crate) fn 説明に理由を添える(&self, 説明: Cow<'static, str>) -> Cow<'static, str> {
        match self {
            Self::理由を添えて押せない(理由) => Cow::Owned(format!("{}: {説明}", 理由.表記())),
            Self::押せる | Self::押せない => 説明,
        }
    }

    // @explain 理由の文。理由を添えていなければ無い。
    pub(crate) fn 理由(&self) -> Option<&押せない理由の文> {
        match self {
            Self::理由を添えて押せない(理由) => Some(理由),
            Self::押せる | Self::押せない => None,
        }
    }

    // @external @explain 押せない見た目にした部品の木へ、理由の文を添えて押せないなら、その理由を説明として付ける。押せない部品では説明の吹き出しが出ないため、押せない状態にした部品の外側の縦積みへ付ける。理由の文が無ければ、木をそのまま返す。インスペクター・編集対象の設定・棚・配置情報の一覧の欄が使う。
    pub(crate) fn 木へ押せない理由の説明を付ける<変更: Clone + 'static>(&self, 木: ノード<変更>) -> ノード<変更> {
        match self.理由() {
            Some(理由) => 縦積み(vec![木]).説明(理由.表記()),
            None => 木,
        }
    }
}
