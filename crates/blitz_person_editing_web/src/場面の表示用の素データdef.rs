//! 場面の表示用の素データ: 会話の場面1つの通信の形。条件と居場所と様子と、声の有無つきの2つの会話と、判定から外した理由(条件の誤り)を持つ。

use blitz_person_editing_core::{会話, 会話の場面, 声の有無Kind, 台詞の声の有無, 人物1人を進行に照らした結果, 場面の声の有無};
use serde::Serialize;

use crate::会話の行の表示用の素データdef::会話の行の表示用の素データ;
use crate::場面の条件の素データdef::場面の条件の素データ;

/// 場面の表示用の素データとは、ブラウザへ送る、会話の場面1つの条件・居場所・様子・1回目の会話・2回目の会話(書いていなければ null)と、条件の誤りの文の並びのことである。
/// 条件に誤りがある場面は、章と時間帯の表の判定から外れる。その理由が、条件の誤りの文である(誤りが無ければ空)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 場面の表示用の素データ {
    条件: 場面の条件の素データ,
    居場所: Option<String>,
    様子: Option<String>,
    会話: Vec<会話の行の表示用の素データ>,
    もう一度話すときの会話: Option<Vec<会話の行の表示用の素データ>>,
    条件の誤りlist: Vec<String>,
}

impl 場面の表示用の素データ {
    /// 人物定義の場面と同じ順に並べる。声の有無は人物定義の場面と同じ数で同じ順に並ぶ。
    pub(crate) fn from場面list(場面list: &[会話の場面], 声: &台詞の声の有無, 照らした結果: &人物1人を進行に照らした結果) -> Vec<Self> {
        場面list.iter().zip(声.場面list()).enumerate().map(|(位置, (場面, 場面の声))| Self::from場面(場面, 場面の声, Self::条件の誤りの文list(照らした結果, 位置))).collect()
    }

    fn from場面(場面: &会話の場面, 声: &場面の声の有無, 条件の誤りlist: Vec<String>) -> Self {
        Self {
            条件: 場面の条件の素データ::from条件(場面.条件()),
            居場所: 場面.居場所().map(|居場所| 居場所.文字列().to_string()),
            様子: 場面.様子().map(|様子| 様子.文字列().to_string()),
            会話: Self::会話の行を並べる(場面.会話(), 声.会話の声の有無list()),
            もう一度話すときの会話: 場面.もう一度話すときの会話().map(|会話| Self::会話の行を並べる(会話, 声.もう一度話すときの会話の声の有無list())),
            条件の誤りlist,
        }
    }

    fn 会話の行を並べる(会話: &会話, 声list: &[声の有無Kind]) -> Vec<会話の行の表示用の素データ> {
        会話.行list().iter().zip(声list).map(|(行, 声)| 会話の行の表示用の素データ::from行と声の有無(行, *声)).collect()
    }

    fn 条件の誤りの文list(照らした結果: &人物1人を進行に照らした結果, 場面の位置: usize) -> Vec<String> {
        照らした結果
            .場面ごとの条件の誤りlist()
            .iter()
            .filter(|誤り| 誤り.場面().位置() == 場面の位置)
            .flat_map(|誤り| 誤り.誤りlist().iter要素().map(ToString::to_string))
            .collect()
    }
}
