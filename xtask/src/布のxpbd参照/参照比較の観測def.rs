//! @explain 参照比較の観測: 布のXPBDの参照比較の終了時報告から採る値。報告の3つの行(題材・差・拘束違反)に1つずつ名前の付いた構造体を持ち、報告全体から採る検証件数と、人が読む要約の文を組む口を持つ。
//! 行ごとの読み取りと、その行だけを読む判定と、要約の断片は3つの構造体が持つ。見出しで行を取り出す工程は `parse.rs`、判定の順は `judgment.rs`、要約の文の継ぎ目は親のこの型が持つ。

#[path = "参照比較の観測def/参照比較の差def.rs"]
mod 参照比較の差def;
#[path = "参照比較の観測def/参照比較の拘束違反def.rs"]
mod 参照比較の拘束違反def;
#[path = "参照比較の観測def/参照比較の題材def.rs"]
mod 参照比較の題材def;

pub(super) use 参照比較の差def::参照比較の差;
pub(super) use 参照比較の拘束違反def::参照比較の拘束違反;
pub(super) use 参照比較の題材def::参照比較の題材;

pub(super) struct 参照比較の観測 {
    pub(super) 題材: 参照比較の題材,
    pub(super) 差: 参照比較の差,
    pub(super) 拘束違反: 参照比較の拘束違反,
    pub(super) 検証件数: u64,
}

impl 参照比較の観測 {
    pub(super) fn 要約(&self, 名前: &str) -> String {
        format!("{名前}{}で、{}、{}", self.題材.要約の断片(), self.差.要約の断片(), self.拘束違反.要約の断片())
    }
}
