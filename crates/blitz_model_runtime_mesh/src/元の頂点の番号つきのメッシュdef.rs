//! @explain @purpose @see 元の頂点の番号つきのメッシュ: エンジンのメッシュと、そのメッシュの頂点ごとの元の頂点の番号の組。
//! エンジンのメッシュの頂点は面の角ごとに作られるので、スキンの重みのように元の頂点が持つ値を、メッシュの頂点へ写すには、どの元の頂点から作った頂点かが要る。
//! 参照: `_doc/設計/プレハブの実行用のデータ構造へのコンパイルの実装の設計.md` の契約1。

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::メッシュデータ;
use blitz_model_editing_core::頂点の番号;

/// @explain @contract 元の頂点の番号つきのメッシュとは、形から作ったエンジンのメッシュと、そのメッシュの頂点の順に並べた、各頂点の元の頂点の番号(位相つきのメッシュの頂点の順の添字)の組のことである。2つの列の長さは等しい。
#[derive(Debug, Clone, PartialEq)]
pub struct 元の頂点の番号つきのメッシュ {
    メッシュ: メッシュデータ,
    元の頂点の番号list: Vec<頂点の番号>,
}

impl M不変Data for 元の頂点の番号つきのメッシュ {}
impl MValueObject for 元の頂点の番号つきのメッシュ {}

impl 元の頂点の番号つきのメッシュ {
    pub(crate) fn fromメッシュと元の頂点の番号list(メッシュ: メッシュデータ, 元の頂点の番号list: Vec<頂点の番号>) -> Self {
        assert_eq!(メッシュ.頂点一覧.len(), 元の頂点の番号list.len(), "メッシュの頂点の数と元の頂点の番号の数が違う");
        Self { メッシュ, 元の頂点の番号list }
    }

    pub fn メッシュ(&self) -> &メッシュデータ {
        &self.メッシュ
    }

    pub fn 元の頂点の番号list(&self) -> &[頂点の番号] {
        &self.元の頂点の番号list
    }

    /// @explain エンジンのメッシュを取り出し、元の頂点の番号を捨てる。
    pub fn intoメッシュ(self) -> メッシュデータ {
        self.メッシュ
    }
}
