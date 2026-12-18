//! @explain @contract @see ゲームのコンポーネント: ゲームのコードが宣言したコンポーネントの値を、目録を読まずに持つ形。コンポーネントの不変の識別子と、欄の名前から欄の値への表である。
//! 目録に無いコンポーネントと、目録に無い欄の値も、この形のまま読み、保存し、消さない(設計正本の判断11)。範囲・選択肢・値の種類が目録と合うかは見ない。照らし合わせるのは画面である(契約B6)。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B1。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::{ゲームのコンポーネントの不変の識別子, コンポーネントの欄の値, 欄の名前};

use super::{値を置き換える欄, 欄の値の置き換えError};

#[derive(Debug, Clone, PartialEq)]
pub struct ゲームのコンポーネント {
    識別子: ゲームのコンポーネントの不変の識別子,
    欄の値map: BTreeMap<欄の名前, コンポーネントの欄の値>,
}

impl M不変Data for ゲームのコンポーネント {}
impl MValueObject for ゲームのコンポーネント {}

impl ゲームのコンポーネント {
    /// @explain 不変の識別子と、欄の名前から欄の値への表から作る。画面は、目録の既定値で埋めた表(`ゲームのコンポーネントの記述::to既定値で埋めた欄の値map`)を渡す。
    pub fn from識別子と欄の値map(識別子: ゲームのコンポーネントの不変の識別子, 欄の値map: BTreeMap<欄の名前, コンポーネントの欄の値>) -> Self {
        Self { 識別子, 欄の値map }
    }

    pub fn 識別子(&self) -> &ゲームのコンポーネントの不変の識別子 {
        &self.識別子
    }

    /// @explain 欄の名前から欄の値への表。保存してある名前のままであり、旧名の欄もある。
    pub fn 欄の値map(&self) -> &BTreeMap<欄の名前, コンポーネントの欄の値> {
        &self.欄の値map
    }

    // @explain @contract 指定した欄の値を置き換えた値。名前を書き換えるときは、保存してある名前の値を外して今の名前で値を入れる。保存してある名前の値が無いときと、今の名前の値が別にあるとき(上書きすると黙って失う)は断る。2つの名前が同じなら、名前のままと同じく、その欄の値を置き換え、無ければ入れる。
    pub(crate) fn try_with欄の値を置き換えた(&self, 欄: &値を置き換える欄, 値: コンポーネントの欄の値) -> Result<Self, 欄の値の置き換えError> {
        let mut 置き換えた後 = self.欄の値map.clone();
        let 書き込む名前 = match 欄 {
            値を置き換える欄::名前のまま(名前) => 名前,
            値を置き換える欄::名前を書き換える { 保存してある名前, 今の名前 } if 保存してある名前 == 今の名前 => 今の名前,
            値を置き換える欄::名前を書き換える { 保存してある名前, 今の名前 } => {
                置き換えた後.remove(保存してある名前).ok_or_else(|| 欄の値の置き換えError::欄の値が無い { 欄: 保存してある名前.clone() })?;
                if 置き換えた後.contains_key(今の名前) {
                    return Err(欄の値の置き換えError::同じ名前の欄の値がある { 欄: 今の名前.clone() });
                }
                今の名前
            }
        };
        置き換えた後.insert(書き込む名前.clone(), 値);
        Ok(Self {
            識別子: self.識別子.clone(),
            欄の値map: 置き換えた後,
        })
    }

    // @explain @purpose 名指した欄へ値を入れた値。同じ名前の値があれば置き換える。インスタンスを切り離すときに、置いた先の公開パラメータの値をコピーの欄へ書き込むために使う。
    #[must_use]
    pub(crate) fn with欄の値を入れた(&self, 欄: &欄の名前, 値: コンポーネントの欄の値) -> Self {
        let mut 入れた後 = self.欄の値map.clone();
        入れた後.insert(欄.clone(), 値);
        Self {
            識別子: self.識別子.clone(),
            欄の値map: 入れた後,
        }
    }

    // @explain 指定した欄の値を外した値。その欄の値を持っていなければ None を返す。
    pub(crate) fn with欄の値を外した(&self, 欄: &欄の名前) -> Option<Self> {
        self.欄の値map.get(欄)?;
        let mut 外した後 = self.欄の値map.clone();
        外した後.remove(欄);
        Some(Self {
            識別子: self.識別子.clone(),
            欄の値map: 外した後,
        })
    }
}
