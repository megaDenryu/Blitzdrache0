//! @explain @purpose @contract 判定の名前: 検収が課す1つの判定を指す名前。破れの文面で「何が破れたか」を名指す。
//!
//! 文字列を所有する形にするのは、パス別や区間別の判定が名前を実行時に組み立てるためである。
//! 原文のリテラルは借りたまま持てるため、固定の名前に確保の計算コストは掛からない。
//!
//! 破れの組み立てをこの型の口だけにするのは、名前の付かない破れを作れないようにするためである。
//! この名前が課す比べのうち、数直線上の位置は`順序を課すこと`が、等しさは`等価を課すこと`が持つ。

#[path = "判定の名前def/等価を課すこと.rs"]
mod 等価を課すこと;
#[path = "判定の名前def/順序を課すこと.rs"]
mod 順序を課すこと;

use std::borrow::Cow;

use super::error::{判定Error, 判定ErrorKind};
use super::判定が比べる値def::判定が比べる値;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 判定の名前(Cow<'static, str>);

impl 判定の名前 {
    /// @explain @contract 原文のリテラルから作る。名前が空であることは書き誤りであるため、定数として使う限りコンパイル時に落ちる。
    pub const fn from定数(文字列: &'static str) -> Self {
        assert!(!文字列.is_empty(), "判定の名前が空である");
        Self(Cow::Borrowed(文字列))
    }

    /// @explain @contract 実行時に組み立てた文字列から作る。パス名や区間名を含む判定がこの口を通る。
    ///
    /// 注意: 名前の無い判定は破れの文面が何も名指せないため、空の文字列は到達したらバグとして落とす。
    pub fn from組み立てた文字列(文字列: String) -> Self {
        assert!(!文字列.is_empty(), "判定の名前が空である");
        Self(Cow::Owned(文字列))
    }

    /// @explain 名前と種類を1つの破れへ組む。比べで表せない破れ(文字列の食い違い等)を課す側がこの口を通る。
    pub fn 破れを組む(&self, 種類: 判定ErrorKind) -> 判定Error {
        判定Error::from名前と種類(self.clone(), 種類)
    }

    /// @explain @purpose 数え上げの結果が空だったことを破れにする。件数0で返すと、続く統計が意味を持たないまま消費側へ渡る。
    pub fn あるはずのものが無い破れ(&self) -> 判定Error {
        self.破れを組む(判定ErrorKind::あるはずのものが1件も無い)
    }

    /// @explain 判定の材料に置いた文字列を数として読み、読めなければ破れにする。報告が文字列のまま運ぶ値がこの口を通る。
    pub fn try_材料を数として読む<数: std::str::FromStr>(&self, 材料: &str) -> Result<数, 判定Error> {
        材料.parse().map_err(|_| {
            self.破れを組む(判定ErrorKind::材料を数として読めない {
                材料: 判定が比べる値::文字列(材料.to_string()),
            })
        })
    }
}

impl std::fmt::Display for 判定の名前 {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き手, "{}", self.0)
    }
}
