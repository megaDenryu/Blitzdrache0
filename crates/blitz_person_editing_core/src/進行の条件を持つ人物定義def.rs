//! @explain @purpose @contract 進行の条件を持つ人物定義: 人物定義と、その会話の場面ごとに進行の定義の番号へ変換した結果。
//!
//! 変換の結果を場面と同じ数・同じ順の1つの List に持ち、場面と条件が別々の List になってずれることを作れなくする。人物のフォルダーを読む経路は、変換できない場面が1つでもあれば作れない形(`try_全員の条件を変換する`)で使う。1人を編集する経路は、変換できない場面を判定から外して誤りとして持つ形(`from定義と進行`)で使う。変換は同じ関数を通す。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::{進行の定義, 進行の条件};

use crate::空でないlist::{try_結果を集める, 空でないList};
use crate::{人物のフォルダーの問題, 人物定義, 会話の場面, 場面の条件の誤り, 場面の番号, 読んだ人物のファイル, 進行に照らした場面};

/// @explain @contract 進行の条件を持つ人物定義とは、人物定義1つと、その人物の会話の場面ごとに進行の定義の番号へ変換した結果の List の組のことである。変換の結果は、会話の場面と同じ数で同じ順に並び、進行の条件か、変換できなかった誤りである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 進行の条件を持つ人物定義 {
    定義: 人物定義,
    場面ごとの変換結果list: Vec<Result<進行の条件, 空でないList<場面の条件の誤り>>>,
}

impl M不変Data for 進行の条件を持つ人物定義 {}
impl MValueObject for 進行の条件を持つ人物定義 {}

impl 進行の条件を持つ人物定義 {
    // @explain @contract 全部の場面の条件を変換する。変換できなかった場面は、誤りを持ったまま判定から外れる。
    pub(crate) fn from定義と進行(定義: &人物定義, 進行: &進行の定義) -> Self {
        let 場面ごとの変換結果list = 定義.rpgの会話().場面list().iter().map(|場面| 場面.条件().try_to進行の条件(進行)).collect();
        Self {
            定義: 定義.clone(), 場面ごとの変換結果list
        }
    }

    // @explain @contract 読めた人物の全員の場面の条件を変換する。1つでも変換できなければ、全員の変換できない場面の問題を、人物のファイル List の順に1件以上並べて返す。
    pub(crate) fn try_全員の条件を変換する(人物のファイルlist: &[読んだ人物のファイル], 進行: &進行の定義) -> Result<Vec<Self>, 空でないList<人物のフォルダーの問題>> {
        try_結果を集める(人物のファイルlist.iter().map(|ファイル| Self::try_fromファイルと進行(ファイル, 進行)))
    }

    // @explain 1人の全部の場面の条件を変換する。変換できない場面ごとに、場面番号(1から数える)を添えた問題を並べる。
    fn try_fromファイルと進行(ファイル: &読んだ人物のファイル, 進行: &進行の定義) -> Result<Self, 空でないList<人物のフォルダーの問題>> {
        let 変換 = Self::from定義と進行(ファイル.読んだ人物定義().定義(), 進行);
        let 問題の列 = 変換.iter場面の条件の誤り().flat_map(|(場面, 誤りlist)| {
            誤りlist.iter要素().map(move |誤り| 人物のフォルダーの問題::場面の条件が進行の定義に合わない {
                ファイル: ファイル.ファイル().clone(),
                識別子: ファイル.識別子().clone(),
                場面番号: 場面.to1始まりの場面番号(),
                誤り: 誤り.clone(),
            })
        });
        match 空でないList::from要素の列(問題の列) {
            Some(問題list) => Err(問題list),
            None => Ok(変換),
        }
    }

    pub(crate) fn 定義(&self) -> &人物定義 {
        &self.定義
    }

    // @explain @contract 変換できた場面だけを、書いた順に、変換した進行の条件と場面の番号を添えて並べる。外した場面があっても、場面の番号は人物定義の場面の List での番号のままである。
    pub(crate) fn iter場面(&self) -> impl Iterator<Item = 進行に照らした場面<'_>> {
        let 場面list: &[会話の場面] = self.定義.rpgの会話().場面list();
        場面list
            .iter()
            .zip(&self.場面ごとの変換結果list)
            .enumerate()
            .filter_map(|(位置, (場面, 変換結果))| 変換結果.as_ref().ok().map(|条件| 進行に照らした場面::new(場面の番号::from位置(位置), 場面, 条件)))
    }

    // @explain 変換できなかった場面と、その誤りを、場面の順に並べる。
    pub(crate) fn iter場面の条件の誤り(&self) -> impl Iterator<Item = (場面の番号, &空でないList<場面の条件の誤り>)> {
        self.場面ごとの変換結果list
            .iter()
            .enumerate()
            .filter_map(|(位置, 変換結果)| 変換結果.as_ref().err().map(|誤りlist| (場面の番号::from位置(位置), 誤りlist)))
    }
}
