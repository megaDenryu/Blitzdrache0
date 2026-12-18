//! @explain @purpose 束へ載せる描画対象の並べ方。件数は計測のために複製する描画対象の数、走査順は束の中で並べる向きである。
//!
//! 2つを1つの型にまとめるのは、どちらも「1つの束の描画対象をどう並べるか」の指定であり、シーンをレンダラー入力へ
//! 変換する経路が常に両方を要るためである。持ち回る側は2つを別々に運ばず、この型1つを運ぶ。
//! フィールドを私有にし、値を変えるときは片方を置き換えた新しい値を返す。起動引数の解釈が1つずつ指定を当てても、作った後の値をその場で書き換えないためである。

use blitz_design::{MValueObject, M不変Data};

use super::{描画対象の走査順, 描画対象数};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画対象の並べ方 {
    件数: Option<描画対象数>, // --object-count指定でSome。指定があるときだけ、複製した描画対象を固定カメラ内の格子へ配置する変換を合成する
    走査順: 描画対象の走査順,
}

impl M不変Data for 描画対象の並べ方 {}
impl MValueObject for 描画対象の並べ方 {}

impl 描画対象の並べ方 {
    /// @explain 件数と走査順から並べ方を作る。件数が無いときは、シーンの描画対象をそのまま載せる。
    pub fn new(件数: Option<描画対象数>, 走査順: 描画対象の走査順) -> Self {
        Self { 件数, 走査順 }
    }

    /// @explain @purpose 複製も並べ替えもしない読み方。チャンクの描画束はシーンの実体をそのまま載せるため、この並べ方だけを使う。
    pub fn そのまま読む() -> Self {
        Self::new(None, 描画対象の走査順::読込順)
    }

    /// @explain 複製する描画対象の件数を読む。複製しないときは無い。
    pub fn 件数(&self) -> Option<描画対象数> {
        self.件数
    }

    pub fn 走査順(&self) -> 描画対象の走査順 {
        self.走査順
    }

    #[must_use]
    pub fn with件数(self, 件数: 描画対象数) -> Self {
        Self { 件数: Some(件数), ..self }
    }

    #[must_use]
    pub fn with走査順(self, 走査順: 描画対象の走査順) -> Self {
        Self { 走査順, ..self }
    }
}
