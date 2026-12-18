//! @explain 場面の表示用の素データ: 会話の場面1つの通信の形。条件と居場所と様子と、声の有無つきの2つの会話と、判定から外した理由(条件の誤り)を持つ。

use blitz_person_editing_core::{場面の表示の材料, 声つきの会話の行};
use serde::Serialize;

use crate::会話の行の表示用の素データdef::会話の行の表示用の素データ;
use crate::場面の条件の素データdef::場面の条件の素データ;

/// @explain @contract 場面の表示用の素データとは、ブラウザへ送る、会話の場面1つの条件・居場所・様子・1回目の会話・2回目の会話(書いていなければ null)と、条件の誤りの文の List のことである。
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
    /// @explain 場面の表示の材料を、受け取った順に映す。材料は核が、場面と声の有無と条件の誤りを場面ごとに組にして並べたものである。
    pub(crate) fn from材料list(材料list: &[場面の表示の材料<'_>]) -> Vec<Self> {
        材料list.iter().map(Self::from材料).collect()
    }

    fn from材料(材料: &場面の表示の材料<'_>) -> Self {
        let 場面 = 材料.場面();
        Self {
            条件: 場面の条件の素データ::from条件(場面.条件()),
            居場所: 場面.居場所().map(|居場所| 居場所.文字列().to_string()),
            様子: 場面.様子().map(|様子| 様子.文字列().to_string()),
            会話: Self::会話の行を並べる(材料.声().会話の声つきの行list()),
            もう一度話すときの会話: 材料.声().もう一度話すときの会話の声つきの行list().map(Self::会話の行を並べる),
            条件の誤りlist: 材料.条件の誤りlist().iter().map(ToString::to_string).collect(),
        }
    }

    fn 会話の行を並べる(行list: &[声つきの会話の行]) -> Vec<会話の行の表示用の素データ> {
        行list.iter().map(|声つきの行| 会話の行の表示用の素データ::from行と声の有無(声つきの行.行(), 声つきの行.声())).collect()
    }
}
