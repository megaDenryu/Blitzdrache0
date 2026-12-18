//! @explain @purpose @contract @see 目録に載せる型List: ゲームのコードが、目録に載せる型を1つずつ並べて書く一覧。並べた型の宣言を記述へ変えて、目録にする。
//! 一覧は実行中に型を探して作らない。ゲームのコードが型を並べて書く(設計正本の節「Unity から持ち込まないもの」)。書き出す実行ファイルは、ゲームのクレートが公開する一覧を受け取り、目録にして書く(契約B5)。

use blitz_design::{MValueObject, M不変Data};

use crate::{目録, 目録に載せる型, 目録に載せる型Listの変換Error, 目録に載せる型の宣言, 記述にできなかった宣言};

/// @proof 目録に載せる型Listとは、ゲームのコードが並べて書いた、目録に載せる型の宣言を、並べた順に持つ列のことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 目録に載せる型List {
    宣言list: Vec<型の名前の付いた宣言>, // ゲームのコードが並べた順
}

// @explain @purpose 宣言1つと、それを書いた Rust の型の名前。記述にできなかったときに、どの型かを示すために持つ。
#[derive(Debug, Clone, PartialEq)]
struct 型の名前の付いた宣言 {
    rustの型の名前: &'static str,
    宣言: 目録に載せる型の宣言,
}

impl M不変Data for 目録に載せる型List {}
impl MValueObject for 目録に載せる型List {}

impl 目録に載せる型List {
    /// @explain 型引数で指定した型の宣言を、列の最後に1つ足した一覧。
    #[must_use]
    pub fn with型<型: 目録に載せる型>(mut self) -> Self {
        self.宣言list.push(型の名前の付いた宣言 {
            rustの型の名前: std::any::type_name::<型>(),
            宣言: 型::目録に載せる型の宣言(),
        });
        self
    }

    /// @explain @contract 宣言を全部記述へ変換して、目録にする。記述へ変換できない宣言が1つでもあれば、それらを全部集めてエラーを返す。記述がそろっても、不変の識別子が重なるか、欄が目録に無い相手を求めればエラーを返す。
    pub fn try_into目録(self) -> Result<目録, 目録に載せる型Listの変換Error> {
        let mut ゲームの物のtraitの記述list = Vec::new();
        let mut ゲームの物の型の記述list = Vec::new();
        let mut ゲームのコンポーネントの記述list = Vec::new();
        let mut 記述にできなかった宣言list = Vec::new();
        for 型の名前の付いた宣言 { rustの型の名前, 宣言 } in self.宣言list {
            let 変換結果 = match 宣言 {
                目録に載せる型の宣言::ゲームの物のtrait(宣言) => 宣言.try_intoゲームの物のtraitの記述().map(|記述| ゲームの物のtraitの記述list.push(記述)),
                目録に載せる型の宣言::ゲームの物の型(宣言) => 宣言.try_intoゲームの物の型の記述().map(|記述| ゲームの物の型の記述list.push(記述)),
                目録に載せる型の宣言::ゲームのコンポーネント(宣言) => 宣言.try_intoゲームのコンポーネントの記述().map(|記述| ゲームのコンポーネントの記述list.push(記述)),
            };
            if let Err(理由) = 変換結果 {
                記述にできなかった宣言list.push(記述にできなかった宣言::from_rustの型の名前と理由(rustの型の名前, 理由));
            }
        }
        if !記述にできなかった宣言list.is_empty() {
            return Err(目録に載せる型Listの変換Error::宣言を記述にできない(記述にできなかった宣言list));
        }
        目録::try_from記述list(ゲームの物の型の記述list, ゲームのコンポーネントの記述list, ゲームの物のtraitの記述list).map_err(目録に載せる型Listの変換Error::目録を作れない)
    }
}
