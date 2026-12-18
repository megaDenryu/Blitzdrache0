//! @explain @contract @see 目録: ゲームのビルドが derive から書き出す、ゲームの物の型の記述とゲームのコンポーネントと trait の記述の列。エディターは読むだけである(契約B5)。
//! 作るときに、不変の識別子が重ならないことと、欄が求める相手が同じ目録にあること、trait の名前が重ならず、型が実装を宣言した trait が目録にあることを検査する。書き出すときも読み込むときも同じ生成処理を通る。
//! 目録のファイルの中身(JSON の文字列)へ変換することと、中身を読んで目録にすることもここに置く。ファイルを開く・書くのは呼び出し側(目録を書き出す実行ファイルと層6)であり、呼び出し側は `目録のファイルのパス` が宣言したパスを使う。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11、`_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5。

#[path = "目録def/目録のファイルの素データdef.rs"]
mod 目録のファイルの素データdef;

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use super::traitの検査::check_traitの記述;
use super::欄が求める相手の検査::check欄が求める相手が目録にある;
use crate::{
    ゲームのコンポーネントの不変の識別子, ゲームのコンポーネントの記述, ゲームの物のtraitの不変の識別子, ゲームの物のtraitの記述, ゲームの物の型の不変の識別子, ゲームの物の型の記述, 目録のファイルのparseError, 目録のファイルの内容破損Error,
    目録の形式のバージョン, 目録の生成Error,
};
use 目録のファイルの素データdef::{形式のバージョンだけの素データ, 目録のファイルの素データ};

/// @proof 目録とは、ゲームのビルドが書き出す、ゲームの物の型・ゲームのコンポーネント・trait の記述の列を備えた値のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 目録 {
    ゲームの物のtraitの記述list: Vec<ゲームの物のtraitの記述>,
    ゲームの物の型の記述list: Vec<ゲームの物の型の記述>,                 // 目録に載せる型の一覧の順
    ゲームのコンポーネントの記述list: Vec<ゲームのコンポーネントの記述>, // 目録に載せる型の一覧の順
}

impl M不変Data for 目録 {}
impl MValueObject for 目録 {}

impl 目録 {
    /// @explain @contract 型・コンポーネント・trait の記述から作る。識別子や trait の名前の重なり、目録に無い相手への参照を断る。
    pub fn try_from記述list(
        ゲームの物の型の記述list: Vec<ゲームの物の型の記述>, ゲームのコンポーネントの記述list: Vec<ゲームのコンポーネントの記述>, ゲームの物のtraitの記述list: Vec<ゲームの物のtraitの記述>
    ) -> Result<Self, 目録の生成Error> {
        let ゲームの物の型の識別子set = try_to重ならない識別子set(ゲームの物の型の記述list.iter().map(ゲームの物の型の記述::識別子), |識別子| {
            目録の生成Error::ゲームの物の型の識別子が重なる(識別子.clone())
        })?;
        let ゲームのコンポーネントの識別子set = try_to重ならない識別子set(ゲームのコンポーネントの記述list.iter().map(ゲームのコンポーネントの記述::識別子), |識別子| {
            目録の生成Error::ゲームのコンポーネントの識別子が重なる(識別子.clone())
        })?;
        check欄が求める相手が目録にある(&ゲームの物の型の記述list, &ゲームの物の型の識別子set, &ゲームのコンポーネントの識別子set)?;
        check_traitの記述(&ゲームの物のtraitの記述list, &ゲームの物の型の記述list)?;
        Ok(Self {
            ゲームの物のtraitの記述list,
            ゲームの物の型の記述list,
            ゲームのコンポーネントの記述list,
        })
    }

    /// @explain 差し込み口の条件に選べる trait の記述を、目録に載せた順に並べた列。
    pub fn ゲームの物のtraitの記述list(&self) -> &[ゲームの物のtraitの記述] {
        &self.ゲームの物のtraitの記述list
    }

    /// @explain @contract 型が指定の trait を実装するか。型か trait が目録に無ければ false を返す。
    pub fn 型がtraitを実装するか(&self, 型: &ゲームの物の型の不変の識別子, 実装するtrait: &ゲームの物のtraitの不変の識別子) -> bool {
        self.findゲームの物の型の記述(型).is_some_and(|記述| 記述.実装するtraitの識別子list().contains(実装するtrait))
    }

    /// @explain ゲームの物の型の記述を、目録に載せる型の一覧の順に並べた列。
    pub fn ゲームの物の型の記述list(&self) -> &[ゲームの物の型の記述] {
        &self.ゲームの物の型の記述list
    }

    /// @explain ゲームのコンポーネントの記述を、目録に載せる型の一覧の順に並べた列。
    pub fn ゲームのコンポーネントの記述list(&self) -> &[ゲームのコンポーネントの記述] {
        &self.ゲームのコンポーネントの記述list
    }

    /// @explain 不変の識別子が当たるゲームの物の型の記述。目録に無ければ無い。
    pub fn findゲームの物の型の記述(&self, 識別子: &ゲームの物の型の不変の識別子) -> Option<&ゲームの物の型の記述> {
        self.ゲームの物の型の記述list.iter().find(|記述| 記述.識別子() == 識別子)
    }

    /// @explain 不変の識別子が当たるゲームのコンポーネントの記述。目録に無ければ無い。
    pub fn findゲームのコンポーネントの記述(&self, 識別子: &ゲームのコンポーネントの不変の識別子) -> Option<&ゲームのコンポーネントの記述> {
        self.ゲームのコンポーネントの記述list.iter().find(|記述| 記述.識別子() == 識別子)
    }

    /// @explain 目録のファイルへ書く中身。読み書きするバージョンを付けた、整形した JSON の文字列である。
    pub fn to目録のファイルの中身(&self) -> String {
        serde_json::to_string_pretty(&目録のファイルの素データ::from目録(self)).unwrap_or_else(|理由| panic!("目録のファイルの素データは文字列以外のキーを持つマップを含まないため JSON へ変換できる(失敗したのはバグである): {理由}"))
    }

    /// @explain @contract 目録のファイルの中身を読んで目録にする。形式のバージョンだけを先に読み、合わなければ残りを読まずにエラーを返す。中身が壊れていてもエラーを返す。
    pub fn try_parse目録のファイルの中身(中身: &str) -> Result<Self, 目録のファイルのparseError> {
        let 読んだバージョン = serde_json::from_str::<形式のバージョンだけの素データ>(中身).map_err(目録のファイルの内容破損Error::from)?.形式のバージョン();
        if 読んだバージョン != 目録の形式のバージョン::読み書きするバージョン {
            return Err(目録のファイルのparseError::形式のバージョンが合わない {
                読んだバージョン,
                読み書きするバージョン: 目録の形式のバージョン::読み書きするバージョン,
            });
        }
        let 素データ = serde_json::from_str::<目録のファイルの素データ>(中身).map_err(目録のファイルの内容破損Error::from)?;
        素データ.try_into目録().map_err(目録のファイルのparseError::from)
    }
}

// @explain @contract 識別子の列を集合へ集める。同じ識別子が2つあれば、2つ目の識別子から作った Error を返す。
fn try_to重ならない識別子set<'a, 識別子の型: Ord>(
    識別子list: impl Iterator<Item = &'a 識別子の型>, 重なりのerrorを作る: fn(&識別子の型) -> 目録の生成Error
) -> Result<BTreeSet<&'a 識別子の型>, 目録の生成Error> {
    let mut 識別子set = BTreeSet::new();
    for 識別子 in 識別子list {
        if !識別子set.insert(識別子) {
            return Err(重なりのerrorを作る(識別子));
        }
    }
    Ok(識別子set)
}
